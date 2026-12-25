# codex-network-proxy

`codex-network-proxy` is the local proxy that enforces the network policy on sandboxed commands. It
runs an HTTP proxy (default `127.0.0.1:3128`) and a SOCKS5 proxy (default `127.0.0.1:8081`), and
allows or blocks each request by host, with a "limited" mode for read-only access.

## Configuration

Inside ccn the policy comes from the selected permissions profile of `config.toml`:

```toml
default_permissions = "workspace"

[permissions.workspace.network]
enabled = true                       # false: no listeners are bound
proxy_url = "http://127.0.0.1:3128"
enable_socks5 = true
socks_url = "http://127.0.0.1:8081"
enable_socks5_udp = true
allow_upstream_proxy = true          # honor HTTP(S)_PROXY/ALL_PROXY for upstream requests
dangerously_allow_non_loopback_proxy = false  # false: binds are clamped to loopback
mode = "full"                        # or "limited": only GET, HEAD and OPTIONS
allow_local_binding = false          # see Policy
dangerously_allow_all_unix_sockets = false    # macOS: any absolute path in `x-unix-socket`

[permissions.workspace.network.domains]
"*.example.com" = "allow"
"localhost" = "allow"
"evil.example" = "deny"

# MITM hooks match HTTPS requests after CONNECT is terminated.
[permissions.workspace.network.mitm]
version = 2                          # required for scoped hooks and credential substitution

[permissions.workspace.network.mitm.hooks.github_write]
host = "api.github.com"
methods = ["POST", "PUT"]
path_prefixes = ["/repos/<OWNER>/"]
action = ["strip_auth"]

[permissions.workspace.network.mitm.actions.strip_auth]
strip_request_headers = ["authorization"]

# macOS: proxy to a unix socket when the request carries `x-unix-socket: <PATH>`.
[permissions.workspace.network.unix_sockets]
"/tmp/example.sock" = "allow"
```

## Policy

- With no `allow` entry in `domains`, every request is blocked. `deny` always wins over `allow`.
- With `allow_local_binding = false`, loopback, private and link-local addresses are blocked unless
  the IP literal (or `localhost`) is allowed. A hostname that resolves to such an address is blocked
  even when allowed; this DNS check is best-effort and does not stop DNS rebinding.
- Limited mode: HTTPS `CONNECT` and SOCKS5 TCP to `:443` need MITM, or they are blocked; SOCKS5 UDP
  and other SOCKS5 TCP are blocked.
- HTTPS MITM is on in limited mode, when MITM hooks are configured, or with `mitm = true`. The CA
  private key stays in the proxy's memory; spawned commands get CA bundle environment variables
  that point at public files under `$CODEX_HOME/proxy/`.
- Unix socket proxying is macOS-only. While it is enabled, all listeners are forced to loopback.

| Pattern in `domains` | Matches |
| --- | --- |
| `example.com` | That host. |
| `*.example.com` | Its subdomains. |
| `**.example.com` | The host and its subdomains. |
| `api?.example.com` | Exactly one byte for `?`, a dot included: `api1.example.com`, not `api.example.com`. |

A bare `*` is rejected. Matching ignores ASCII case; write an internationalized domain in its
Punycode spelling.

A blocked request gets `403` with the header `x-proxy-error`:

- `blocked-by-allowlist`
- `blocked-by-denylist`
- `blocked-by-method-policy`
- `blocked-by-mitm-hook`
- `blocked-by-mitm-required`
- `blocked-by-policy`

## Running it alone

Put the policy in a JSON file:

```json
{
  "network": {
    "enabled": true,
    "proxy_url": "http://127.0.0.1:3128",
    "enable_socks5": false,
    "enable_socks5_udp": false,
    "allow_upstream_proxy": false,
    "allow_local_binding": false,
    "mode": "full",
    "mitm": false,
    "domains": {
      "api.example.com": "allow"
    }
  }
}
```

```bash
cargo run -p codex-network-proxy -- --config <CONFIG_FILE>
```

`network.enabled` must be `true`, and unknown policy fields are rejected. The file may carry a
top-level `metadata` value and omit `constraints`. With `--strict`, unknown fields are rejected at
every level and `constraints` is required (`StaticNetworkProxyConfig::from_slice_strict` in the
library).

Point a client at it:

```bash
export HTTP_PROXY="http://127.0.0.1:3128"
export HTTPS_PROXY="http://127.0.0.1:3128"
export WS_PROXY="http://127.0.0.1:3128"
export WSS_PROXY="http://127.0.0.1:3128"
export ALL_PROXY="socks5h://127.0.0.1:8081"   # with enable_socks5
```

### Consult a policy engine on Unix

An embedded proxy can use `NetworkProxyBuilder::policy_decider`. To use a separate policy
process with the standalone executable, run

```bash
codex-network-proxy --config /path/to/network-proxy.json --strict --policy-socket /run/policy/ask.sock
```

The resolved JSON must explicitly set `constraints.allowlist_expansion_enabled` to `true`.
Never enable expansion for a fixed managed allowlist. `--strict` validates the configuration.
Use a canonical path to a private socket (0600) in a private directory (0700).
The proxy checks the peer UID against the socket owner. Isolate that UID, the
configuration, and the whole path from the workload.
Use a dedicated socket for each policy context. Workload Unix socket grants cannot be
combined with this option, since an allowed path could alias the policy socket.

Explicit domain denials win. Static allows skip the engine, so omit grants that the engine
needs to review. On a reviewable miss the proxy opens one Unix stream and writes a JSON
line such as `{"host":"example.org","port":443}`. The engine reads the line, returns
the JSON boolean `true` or `false` (at most 16 bytes), and closes the stream.
Only `true` approves. Set `network.allow_upstream_proxy` to `false` to enforce
address restrictions at the final dial. By default the proxy can inherit an upstream
proxy from the environment. In that case the upstream may resolve the name again
and choose an IP that the proxy cannot check.

The answer covers the current TCP destination check. A CONNECT or SOCKS tunnel can carry
many requests. UDP misses stay denied. The proxy sends no path, headers, body, or
command identity and never saves a domain grant.
An unavailable engine, invalid reply, 30-second timeout, or more than 32 pending checks
denies the affected request. Without `--policy-socket`, misses stay denied.

### Review individual HTTP requests

Add `--review-requests --ignore-proxy-env` to the strict policy socket command.
Only a parsed HTTP request can be approved. A CONNECT miss by itself is denied.
Explicit denials still win. On an eligible miss the proxy holds one request
before upstream DNS, dialing, or credential substitution. Static allows retain
their usual behavior. Direct transport is required. Opaque tunnels, upgrades,
trailers, ambiguous paths, unsupported methods, and bodies over 16 MiB cannot
escalate. The shared buffer budget limits concurrency. Body reads time out
after 30 seconds.

The JSON line adds `protocol` and a `transaction` with `method`, `body_bytes`,
`target_sha256`, `headers_sha256`, and `body_sha256`. The lower-case hex hashes
cover the original path with query, parsed header fields, and untransformed body.
Header fields are sorted by lower-case name with values in received order. Each
name and value is prefixed by its byte length as a big-endian u64. The engine
can recognize known inputs but cannot inspect their contents. Treat hashes as
sensitive. Return the JSON string `"allow_once"` and close this stream to approve
only that request. A boolean, malformed answer, timeout or disconnect denies it.

For HTTPS misses, enable `network.mitm` and supply `--mitm-ca-certificate`
and `--mitm-ca-key`. Only the public certificate belongs in the client's trust
store. CONNECT starts a local TLS handshake. The proxy allows up to 32 pending
review handshakes, each with a 10-second deadline. This deadline does not
apply to established tunnels. Every inner request gets a fresh
decision with `protocol: "https_connect"`, including repeats on the same tunnel.
Without interception only plain HTTP misses can be reviewed.

### Run under a supervisor

For a host supervisor, `--http-addr 127.0.0.1:0` and `--socks-addr 127.0.0.1:0`
override only local listener addresses; the policy file is unchanged. Overrides must be
loopback addresses. `--ready-file /run/proxy/generation-ready.json` atomically creates a
new JSON file after listeners are reserved and started:
`{"http_addr":"127.0.0.1:PORT","socks_addr":null}` (or the SOCKS address when enabled).
Use a fresh path for each launch in a private supervisor directory. The workload must
be unable to write or replace the file or any parent directory, or it can forge readiness.
File permissions alone cannot protect the marker from a workload running as the same user.
Monitor the process and close workload routing when it exits.

`--ignore-proxy-env` disables environment-selected upstream proxies without changing the
resolved policy, including for intercepted HTTPS. This permits direct transport when the
host has its own routing adapter and avoids accidentally looping through inherited proxy
variables. `--mitm-ca-certificate PATH --mitm-ca-key PATH` selects host-owned CA material
when the policy already enables interception. Both paths are required; keep the private
key outside the workload. These runtime options do not widen domain or method permissions.

### Controller lifetime on Linux

With `--strict --policy-socket PATH --policy-session`, omit `--config`. The first
stream receives a four-byte big-endian length and at most 1 MiB of JSON
`[strict_policy_json_string, managed_review_domains]`. Managed review selectors
travel separately because ordinary JSON cannot grant or override them. The
controller holds the stream open. The proxy watches it during startup and while
serving requests. EOF, a read error or unexpected data cancels startup or stops
the running proxy and its tunnels. There is no heartbeat. If the controller hangs
or another process keeps its end open after a crash, statically allowed traffic
can continue.

The proxy can exit during a stalled readiness write. Use a fresh private directory
for each launch and clean up any remaining files after the process exits.
Further connections must have the same controller PID and add
`protocol` (`http`, `https_connect`, or `socks5_tcp`) to the question.
Use a new socket and process for each session. The server must authenticate
the expected child before sending the policy or handling any questions.

## Library API

```rust
use codex_network_proxy::{NetworkProxy, NetworkDecision, NetworkPolicyRequest};

let proxy = NetworkProxy::builder()
    .state(state) // Arc<NetworkProxyState>, required
    .http_addr("127.0.0.1:8080".parse()?)
    .policy_decider(|request: NetworkPolicyRequest| async move {
        if request.command.as_deref().is_some_and(|c| c.starts_with("curl ")) {
            return NetworkDecision::Allow;
        }
        NetworkDecision::deny("policy_denied")
    })
    .build()
    .await?;

let handle = proxy.run().await?;
handle.shutdown().await?;
```

The decider (`NetworkPolicyDecider`) gets the `command` and `exec_policy_hint` the embedding
program supplies, so an approved command can be given network access. It is asked only about
`not_allowed` (a host missing from the allowlist), never about `denied` or `not_allowed_local`.

## Tool-call attribution

With `CODEX_TOOL_CALL_ATTRIBUTION_PROXY` set in the executor's environment to the HTTP(S) URL of
an upstream proxy, requests sent through that proxy carry `x-openai-internal-tool-call-id` (on a
plaintext HTTP request, or on the outer HTTPS CONNECT), which that proxy is expected to strip.
Other destinations get no such header.

## Audit events

Each policy decision is a `tracing` event named `codex.network_proxy.policy_decision` with
`target=codex_otel.network_proxy`. It carries no URL, path or query.

| Field | Value |
| --- | --- |
| `event.name`, `event.timestamp` | The name above; RFC 3339 UTC, milliseconds |
| `network.policy.scope` | `domain` (host policy) or `non_domain` (mode guard, proxy state, unix sockets) |
| `network.policy.decision` | `allow`, `deny` or `ask` |
| `network.policy.source` | `baseline_policy`, `mode_guard`, `proxy_state` or `decider` |
| `network.policy.reason`, `network.transport.protocol` | The reason and the protocol |
| `network.policy.override` | `true` only when the decider allowed a `not_allowed` host |
| `server.address`, `server.port` | The destination; `unix-socket` and `0` for a blocked unix socket |
| `http.request.method`, `client.address` | `none` and `unknown` when absent |
| `execution.id` | The execution the request belongs to |

When the embedding program supplies them, an event also has `launch.trace_id`, `launch.span_id`,
`conversation.id`, `tool.call_id`, `executor.environment_id`, `executor.registration_id`,
`app.version`, `auth_mode`, `originator`, `user.account_id`, `user.email`, `terminal.type`, `model`
and `slug`.

## AWS signing

A trusted `aws_sigv4` action pairs a `placeholder_access_key_id`, which the command sees, with a
real `access_key_id`, `secret_access_key` and optional `session_token`. These three name files or
environment variables of the proxy process and are read at startup.

In ccn, also turn on `credential_masking` under `[features]` in `config.toml`. Sandboxed local
commands then find dummy credentials in the standard AWS environment variables, and the AWS CLI or
SDK signs with them. When a request passes the hook's host, method and path, the proxy recognizes
the placeholder and signs again with the real credentials.

- With several pairs, set `AWS_ACCESS_KEY_ID` to the placeholder you want. A command that sets
  another access key or `AWS_PROFILE` keeps its own identity.
- Credentials kept in files need filesystem permissions that stop commands from reading them.
- Denied: a placeholder with an invalid scope or signature, presigned URLs, SigV4a, AWS signed
  streams and declared trailers.
- A literal payload is buffered, 8 MiB by default and 16 MiB at most, within 30 seconds. An explicit
  `UNSIGNED-PAYLOAD` streams; OpenSearch Serverless does not take one.

## Secret substitution

An injected header with a `placeholder` is replaced only when its whole value equals the
placeholder; a missing, different or duplicate value blocks the request. It needs HTTPS on port 443
and cannot change routing or framing headers.

`body_secret_substitution` replaces markers in a request body:

| Key | Meaning |
| --- | --- |
| `replacements` | Up to 32 entries with a `placeholder` (16 to 256 opaque ASCII bytes) and a `secret` source (at most 64 KiB). |
| `port` | The HTTPS port. |
| `max_body_bytes` | The limit before and after replacement: 8 MiB by default, 16 MiB at most. |

- Replacement is byte for byte, with no JSON or form escaping: choose markers that fit the encoding.
- Refused: compressed payloads, trailers, payload-integrity headers, AWS streaming signatures,
  overlapping markers, more than 65,536 occurrences, and a search of more than 256 MiB of byte
  comparisons.
- A request may match one signing action and one body substitution. Signing comes last.
- Eight requests are buffered at a time; another waits up to five seconds.
