# Claude Code 兼容性

<p align="right">
    <a href="../claude-compat.md">English</a> | <strong>中文</strong>
</p>

本 fork 直接读取 Claude Code 存放在主目录和项目中的配置，使技能和指令只需维护一份，两个工具都能使用。整个过程不复制也不生成内容，无需任何额外设置，只要下面这些文件存在，就会被使用。

用户的 Claude Code 配置目录默认为 `~/.claude`。可在启动环境中设置 `CLAUDE_CONFIG_DIR` 来改用其他目录，用于 MCP 的 `.claude.json` 也取自该目录。项目配置仍位于项目自己的 `.claude` 下。在环境中设置 `CCN_CLAUDE_COMPAT=0` 会关闭整个模式。

本文结构如下：

- “读取的内容”列出本 fork 用到的全部 Claude Code 文件和设置，以及它们最终被转换为什么。
- “与 Claude Code 的差异”介绍可以使用、但行为与 Claude Code 不完全一致的功能。这部分按领域逐项说明，每张表都将 Claude Code 的行为与本 fork 对应的做法并列展示。
- “完全兼容”介绍行为与 Claude Code 一致的功能，以及实现这种一致性的机制。
- “留给 jjcn”介绍 Claude Code 具备、但 ccn 留给 jjcn 处理的功能。这些功能需要对 Codex 做较深改动，因此 ccn 把它们留给 jjcn，并列出 Codex 目前最接近的替代方案。
- “不打算做”介绍 ccn 不会做的内容，包括与 Codex 核心绑定的差异（表中会说明 ccn 在这些方面提供的行为），以及超出其范围的功能。

各表格把当前行为和后续跟进放在同一行。**ccn 状态**记录已完成工作的日期和提交。候选功能要么能放进兼容层，要么只需少量改动就能复用现有的 Codex 接口。部分候选功能只描述能够纳入兼容层的部分。标记为延后的行需要 harness 做更深入的改动。保持现有覆盖，意味着该行记录的兼容情况仍是 ccn 的目标。** P0** 覆盖配置查找、信任与权限。** P1** 覆盖共享指令，以及使用技能、钩子、工具、代理、MCP 和插件的常规工作。** P2** 覆盖输出、呈现和较小的边界情况。本次更新涉及的候选功能和工作，其优先级显示在 ccn 状态单元格中。

**jjcn** 列为属于 [jjcn](https://github.com/SotA-Harness-Lab/jumbo-jet-claw-cod-ntr) 的工作给出建议目标；jjcn 接收 ccn 的兼容性改动。** 完整目标**涵盖该行在所述范围内记录的行为。** 部分目标**列出 jjcn 计划支持的子集。jjcn 已有的实现会注明日期和提交。破折号表示该行没有单独的 jjcn 目标。目标只说明范围，不给出时间安排。

每个功能只出现在一个章节中。某项功能只能部分工作时，已实现的部分放在“与 Claude Code 的差异”或“完全兼容”中，缺失的部分放在最后两个章节之一。

全文中的“Codex”指本程序，即带有兼容层的上游 Codex。

行为各列所依据的版本和日期见“Claude Code 的比较基准”。当这些描述对照更新版本核对后，请更新该节。

## Claude Code 的比较基准

Claude Code 每隔几天就会变化，因此任何关于它的描述都只在标注日期内有效。每张表的“Claude Code”列上次核对于 **2026-11-21**，依据如下：

| 来源 | 状态 |
| --- | --- |
| Claude Code 文档 `https://code.claude.com/docs/en/`（包括 `hooks`、`skills`、`sub-agents`、`mcp`、`memory`、`permissions`、`permission-modes`、`settings`、`tools-reference`、`plugins-reference` 页面，以及索引 `https://code.claude.com/docs/llms.txt`） | 内容为 2026-11-20 访问时的状态，当时其变更日志（`https://code.claude.com/docs/en/changelog`）中的最新版本是 2026-11-19 发布的 **2.1.329**；变更日志本身读取于 2026-11-21，已更新到 2026-11-20 发布的 **2.1.330** |
| Claude Code 源码的参考副本 | 状态截至 2026-11-16。其中没有标明对应的 Claude Code 发布版本，但最早的提交日期是 2026-03-31，介于 2.1.87（2026-03-29）和 2.1.89（2026-04-01）之间；其维护者只合入了少量后续改动。变更日志从 2.1.89 起新增的功能，已在这份副本中逐一查找过 |

两者不一致时，以文档为准；对于只有文档才有的内容，单元格会写“较新版本”，如果文档给出了引入该改动的发布版本，也会一并注明。未注明版本的单元格，表示在文档与源码中查到的结果一致，或该情况仅在源码中查到。

保持更新：

- 从上面点名的版本开始，将变更日志读到最新版本，并在上述页面中查看变化；修正受影响的表格行，为每个新功能新增一行，当本 fork 或 Claude Code 的兼容情况发生变化时，还要把相应的行移到另一个章节。
- 然后再修改本节的日期和版本，而且只能在上述工作全部完成之后修改。这个日期表示每张表都已对照该版本核对过。
- 当本 fork 改变对某个 Claude Code 功能的处理方式时，要在同一个提交中修改对应行，包括其状态；该提交自身的 id 会在下一次提交时补上，因为一个提交无法引用自身。移动到“完全兼容”或“与 Claude Code 的差异”的行，也要连同新状态一起移动。

## 本 fork 专属设置（ccn-config.toml）

只有本 fork 才有的设置放在单独的文件 `$CODEX_HOME/ccn-config.toml` 中（默认是 `~/.codex/ccn-config.toml`），不会放进 Codex 的 `config.toml`，后者只保留上游 Codex 的设置。每次加载配置时，也就是在每个会话开始时，程序都会读取该文件一次。所有键都是可选的；文件不存在时使用默认值。文件无法解析，或某个键的值类型不正确时，程序会报告一条启动警告并改用默认值，Codex 仍会启动。这里没有列出的键或小节不做处理，只在日志中注明，以便程序的另一个构建或后续版本能在同一个文件里保存自己的设置。

```toml
[claude]
# Offer the model Claude Code's tool set in place of Codex's (see "Claude tool set").
tools = false

[claude.plugins]
# Claude Code plugins to use even when they are found incompatible with Codex
# (see "Which plugins are used"), by their <plugin>@<marketplace> id.
enable = []

[hooks.models]
# Which Codex model judges a `prompt` or `agent` hook in the place of the Claude model its
# handler names (see "Hooks"), and runs a subagent in the place of the Claude model its file
# or the `Agent` call names (see "Subagents"). `default` is for a hook handler that names none.
# default = "gpt-5.5-mini"
# haiku = "gpt-5.5-mini"
# "claude-sonnet-4-6" = "gpt-5.5"

[ui]
# The TUI's language, a BCP 47 tag ("en", "zh-CN"); the system's language when left out.
# language = "zh-CN"

[version]
# The Codex version reported to the service (see "The version reported to the service").
# Set `override` to have that version reported as it is; the program then looks nothing up.
# override = "0.171.0"
# The latest official Codex release. The program writes this key itself.
# upstream = "0.171.0"
```

| 键 | 类型 | 默认值 | 作用 |
| --- | --- | --- | --- |
| `claude.tools` | 布尔值 | `false` | 用 Claude 工具集替代 Codex 的工具 |
| `claude.plugins.enable` | 字符串列表 | `[]` | 即使发现不兼容也会使用的 Claude Code 插件 |
| `hooks.models` | 字符串表 | 空 | Claude 模型名或其一部分到 Codex 模型的映射，该 Codex 模型负责判定指定了该 Claude 模型的 `prompt` 和 `agent` 钩子，并运行指定了该模型的子代理；`default` 用于未指定模型的钩子 |
| `ui.language` | 字符串 | 系统语言 | TUI 使用的语言，取值为简体中文（`zh-CN`）或英文；没有对应翻译的语言按英文显示 |
| `version.override` | 字符串 | 未设置 | 按原样上报给服务的 Codex 版本；设置该项后，不再查找最新版本 |
| `version.upstream` | 字符串 | 未设置 | 最新的 Codex 官方版本，由程序自动写入，在未设置 `version.override` 时上报 |

TUI 在启动时读取一次 `ui.language`；如果设置了环境变量 `CCN_LANGUAGE`，则以它为准（驱动程序的测试以 `CCN_LANGUAGE=en-US` 运行，`just test` 也是如此，因为这些测试查找的是英文文本）。`CCN_CLAUDE_COMPAT=0` 会覆盖 `claude` 下的各个键：设置后，Claude 工具集和 Claude Code 的插件都不会使用。

### 上报给服务的版本

Codex 每次请求都会向服务上报自己的版本，服务据此决定程序可以使用哪些模型。从源码构建的版本号是 `0.0.0`，服务会拒绝 ChatGPT 账号使用这个版本（“The '<model>' model is not supported when using Codex with a ChatGPT account”）。因此，程序启动时会从 `[version]` 中读取要上报的版本：

- 设置了 `override` 时，按原样上报它的值，不进行任何查找。
- 否则上报 `upstream`。每次从终端启动时，程序都会在后台查找最新的官方 Codex 版本（npm 包 `@openai/codex` 的 `latest` 标签），并把它写入 `upstream`，文件的其余部分保持不变，这样下一次启动就能直接上报该版本，无需等待。无人交互的启动（脚本中的 `ccn exec`、后台服务器）按 `upstream` 的值上报，不进行查找。
- 两者都未设置时，上报构建自身的版本，并且任何启动都会进行查找。构建版本为 `0.0.0` 时，程序会询问是否等待查找结果：选择等待，本次启动就上报查到的版本；选择不等待，则继续按 `0.0.0` 运行，同时由查找过程记下该版本，供下一次启动使用。没有人可询问的启动会等待，最多 15 秒。

每个进程的版本只确定一次。已经运行的后台服务器会一直使用启动时的版本，直到重启。两个版本不同时，TUI 标题栏会显示构建自身的版本，并在旁边显示上报的版本（`v0.0.0, reporting 0.172.0`）；`ccn --version` 以及 CLI 与后台服务器之间的版本检查仍使用构建自身的版本。

## 读取的内容

| Claude Code | 在 Codex 中 | 生效时机 |
| --- | --- | --- |
| `~/.claude/skills/` | 用户技能根目录，与 `~/.agents/skills` 并列 | 与其他技能根目录相同 |
| 项目的 `.claude/skills/` | 仓库技能根目录，与 `.agents/skills` 并列，从项目根目录到工作目录的每一级目录中都有 | 与其他技能根目录相同 |
| `~/.claude/commands/`，以及项目的 `.claude/commands/` | 按文件路径命名的技能 | 与其他技能根目录相同 |
| `~/.claude/CLAUDE.md` | 追加到全局指令中，位于 `$CODEX_HOME/AGENTS.md` 之后 | 下一次请求时 |
| `~/.claude/rules/**/*.md` 中不含 `paths:` 的文件 | 按路径排序，追加在 `CLAUDE.md` 之后 | 下一次请求时 |
| `CLAUDE.md`、`.claude/CLAUDE.md`、不含 `paths:` 的 `.claude/rules/**/*.md`、`CLAUDE.local.md` | 项目指令，位于项目的各个 `AGENTS.md` 文件之后 | 加载项目指令时 |
| `~/.claude/projects/<project>/memory/` | Claude Code 写入记忆的说明和 `MEMORY.md` 索引，作为项目指令排在最后；该目录在沙箱中可写 | 加载项目指令时 |
| 带 `paths:` 的规则，以及工作目录下各级目录中的指令文件 | 处理它们所覆盖的文件时，展示给模型 | 立即生效 |
| `~/.claude/settings.json`，以及工作目录和仓库根目录下的 `.claude/settings.json`、`.claude/settings.local.json` 中的 `hooks` | 钩子，与 Codex 自己的钩子并列 | 下一条提示词或下一次工具调用时 |
| 上述文件中的 `env` | 添加到 Codex 所运行命令的环境中 | 下一条提示词或下一次工具调用时 |
| 上述文件中的 `effortLevel` | 当 Codex 自身的配置未设置时，作为默认推理强度 | 下一次会话时 |
| `~/.claude/settings.json` 和受信任项目的设置中的 `language` | 当 Codex 自身的开发者提示词未设置时，作为回复语言 | 下一次会话时 |
| 上述文件中的 `claudeMdExcludes` | 不读取 glob 覆盖的指令文件、规则和导入内容 | 加载指令时 |
| `~/.claude/settings.json` 的 `permissions` 中的 Bash 规则 | 在 Claude 工具集关闭时，作为命令规则（execpolicy） | 下一条提示词或下一次工具调用时 |
| 三个设置文件中的 `permissions.allow`、`ask`、`deny` | 在 Claude 工具集开启时，每次调用前都会检查 | 下一次工具调用时 |
| `~/.claude/settings.json` 的 `permissions.denyInsteadOfPrompting` | 对于自身的 `ask` 规则会提示确认的调用，Claude 工具集直接拒绝 | 下一次工具调用时 |
| `~/.claude/agents/**/*.md`、`.claude/agents/**/*.md` | 代理角色 | 描述在下一次会话时生效，指令在每次启动时生效 |
| `~/.claude.json` 的 `mcpServers`，以及 `.mcp.json` 中已获批准的服务器 | MCP 服务器，与 Codex 自己的 MCP 服务器并列 | 启动 MCP 服务器时 |
| 在 Claude Code 中安装并启用的插件 | Codex 插件，从各自的安装路径加载：技能、命令、代理、MCP 服务器、钩子 | 下一次会话时 |

## 与 Claude Code 的差异

### 指令与规则

`CLAUDE.md`、`CLAUDE.local.md` 以及规则文件。它们的查找和布局方式与 Claude Code 相同（参见“完全兼容”）。下面各行列出的是不同之处。

| 行为 | Claude Code | Codex | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| 在模型上下文中的位置 | 系统提示词之后的一条用户消息，标题为 `Codebase and user instructions are shown below` | 用户文件放在 `$CODEX_HOME/AGENTS.md` 之后，项目文件放在项目的 `AGENTS.md` 文件之后，都位于 Codex 的指令消息中 | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** | **部分目标。** 在支持两种指令格式的同时，为仅使用 Claude 的会话对齐指令顺序与优先级。 |
| 围绕它们的文字 | 没有 Codex 的那些文字 | 一段简短的前言会告诉模型：全局指令来自 Claude Code，`/<name>` 表示同名的技能，而且其中提到的钩子可能不会在 Codex 中运行 | 完成于 2026-11-17（`13979cd030`）。**保持现有覆盖。** | **部分目标。** 为 Claude 来源使用兼容的提示词，同时保留各提供商特有的上下文。 |
| 大小限制 | Codex 未设限制 | 它们不会按 `project_doc_max_bytes` 截断，该设置仍然适用于 `AGENTS.md`，而全局指令从不截断。Codex 针对 `project_doc_max_bytes`（默认 32 KiB）的启动警告只统计项目的 `AGENTS.md` 文件，这些文件确实会被该设置截断；全局指令和 Claude Code 的文件不计入该警告 | 完成于 2026-11-17（`13979cd030`）；2026-11-22 起，警告仅统计 `AGENTS.md`。**保持现有覆盖。** Claude Code 也不会截断这些文件；对于过大的文件，它会给出警告（参见上面的“指令与规则”）。 | — |
| 何时显示带 `paths:` 的规则，或工作目录下某个目录中的指令文件 | 当 `Read` 访问它们覆盖的文件时显示；在较新版本中，当 `Edit`、`Write`，或针对单个文件执行 `cat`、`head`、`tail`、`sed -n` 或 `grep` 时，也会触发显示（2.1.293） | 每次工具调用之后，针对以下文件显示：shell 命令读取的文件（Codex 的命令解析器所能识别的 `cat`、`sed -n`、`head` 等命令）；`grep` 或 `rg` 只指定单个文件时所搜索的那个文件（同一命令中先执行 `cd` 时不算）；补丁新增、修改或移动到的文件；以及使用 Claude 工具集时，`Read`、`Write` 或 `Edit` 指定的文件 | 完成于 2026-11-21。**保持现有覆盖。** 本 fork 已经计入 Claude Code 较新版本所计入的文件，此外还会计入补丁或其他 shell 命令触及的文件。 | — |
| 此类文件如何显示 | 随触发它的读取一并显示 | 每个会话一次，作为一条开发者消息显示，标题与其他指令文件相同 | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** | **完整目标。** 为按需指令对齐消息形态与重新加载生命周期。 |
| 按需显示的过大文件 | 超过大小限制（40,000 字符）的嵌套 `CLAUDE.md` 只加载开头部分（2.1.309）；即使文件大于剩余上下文，也仍会附加 | 按需显示的每个文件都会在 40,000 字符处截断，并附一行文字说明它已被截断；截断后仍大于剩余上下文的文件不会被附加，而是用一行文字指出该文件，并说明在一次压缩之后处理它覆盖的文件时，它就会显示 | 完成于 2026-11-21。**保持现有覆盖。** 剩余上下文容纳不下的文件会迫使对话进入压缩；只指出文件名，直到再次处理它覆盖的文件，就能让这一轮继续进行。 | **部分目标。** 在提供商暴露所需预算时，对齐附加与截断规则。 |
| 生效范围 | 任何地方 | 仅当会话环境运行在本机上时 | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** | **部分目标。** 通过兼容的执行器文件 API 支持远程发现。 |
| 项目文件中位于工作目录之外的 `@<path>` 包含项 | 用户为该项目批准外部包含后加载，且只询问一次 | 从不加载 | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** | **部分目标。** 通过显式的信任与批准处理来解析外部指令包含项。 |
| `AGENTS.md` | 较新版本（2.1.277 起）在未找到 `CLAUDE.md` 时会读取它 | 始终读取，且位于 `CLAUDE.md` 文件之前，因为它是 Codex 自己的指令文件 | 已完成（上游 Codex）。**保持现有覆盖。** | **部分目标。** 为 Claude 风格的会话提供仅使用 Claude 指令源的选项。 |
| 还有哪些操作算作处理文件 | 提示词中用 `@` 指明的文件，以及 IDE 中打开的文件 | 仅工具调用 | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** | **部分目标。** 在路径元数据可用时，识别相关的 IDE 与附件事件。 |
| `claudeMdExcludes` | 合并后的绝对路径 glob 会按链接路径或其目标跳过指令文件、规则与导入项。托管指令无法被排除 | 用户 glob 作用于用户指令。用户设置和受信任的本地项目设置作用于项目指令与按需规则。项目设置作用于本地会话；托管设置仍不在此加载器的范围内 | 完成于 2026-11-22。**P0 部分完成。** 共享指令加载器会在读取文件之前应用排除项 | **部分目标。** 将项目设置应用于初始的用户指令加载，并在托管设置可用时使用托管排除项。 |
| `CLAUDE_CONFIG_DIR` | 选择用户配置与状态目录。可以在启动环境中设置，也可以在用户设置与托管设置中设置 | 启动环境为设置、权限、指令、钩子、技能、子代理、插件、自动记忆以及 `.claude.json` 中的 MCP 条目选择目录 | 完成于 2026-11-22。**P0 部分完成。** 启动器覆盖 | **部分目标。** 在启动时解析用户设置或托管设置中声明的重定向。 |
| 针对过大指令文件（超过 40,000 字符）的警告 | 启动时显示；较新版本会随模型的上下文窗口缩放阈值（2.1.169） | 启动警告中会出现 Claude Code 的警告（`Large CLAUDE.md file detected (N chars > 40,000)` 以及相关文件），针对用户文件和项目文件；阈值仍为 40,000 字符 | 完成于 2026-12-01 | — |

### 技能、斜杠命令与调用方式

| 行为 | Claude Code | Codex | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| 哪些文件夹算作技能 | `<root>/<name>/SKILL.md`，位于根目录下一层；跟随目录符号链接；同一技能即使经两条路径到达，也只列出一次 | Codex 的规则：嵌套文件夹最多六层，跟随目录符号链接，跳过隐藏文件夹（如 `.trash`）；同一技能若可通过符号链接从两个根目录到达，只列出一次 | 完成于 2026-11-17（`13979cd030`）。**保持现有覆盖。** Codex 的规则能找到 Claude Code 找到的每一个技能；沿用这些规则也能保留 Codex 自身用户放在更深层级的技能。 | — |
| 使用的 frontmatter 字段 | `name`、`description`、`when_to_use`、`arguments`、`argument-hint`、`allowed-tools`、`model`、`effort`、`context`、`agent`、`hooks`、`paths`、`disable-model-invocation`、`user-invocable`、`version`、`shell` | `disable-model-invocation`、`description`、`when_to_use` 和 `arguments`（见“完全兼容”）；`user-invocable`、`argument-hint`、`paths`、`allowed-tools`，以及带 `agent`、`model` 和 `effort` 的 `context: fork`（见下文）；其余字段见“留给 jjcn” | 完成于 2026-11-17（`2471894159`）。**保持现有覆盖。** 其余字段列在“留给 jjcn”中，每项都有自己的状态。 | **部分目标。** 支持那些需要改动调用、钩子或代理生命周期的字段。 |
| `disable-model-invocation: true` | 不会向模型提供该技能 | 相同，除非技能的 `agents/openai.yaml` 中显式设置的 `allow_implicit_invocation` 另有规定；`$<name>` 仍可运行该技能 | 完成于 2026-11-17（`2471894159`）。**保持现有覆盖。** 这个例外是 Codex 自身用于该技能的文件中的一项设置，而 Claude Code 技能没有这样的文件，除非其作者自行添加了一个。 | — |
| 参数中的 shell 运算符和 glob | 丢弃 | 作为普通文字保留 | 完成于 2026-11-17（`0d118bdf09`）。**保持现有覆盖。** | **部分目标。** 通过获授权的 shell 调用路径，与文档中描述的参数展开行为保持一致。 |
| 并非本机文件的技能（Codex 的云端与远程环境技能） | 在部分版本中，Claude Code 有自己的几类技能，包括 MCP 服务器的技能和 claude.ai 账户的技能 | 不会像 Claude Code 那样展开此类技能 | 完成于 2026-11-17（`0d118bdf09`）。**保持现有覆盖。** | **部分目标。** 通过受支持的远程执行器解析并展开技能。 |
| 内置命令与同名技能 | 技能会取代内置命令（但不取代其别名） | 内置命令优先 | 完成于 2026-11-17（`0d118bdf09`）。**保持现有覆盖。** | **完整目标。** 在 jjcn 的命令注册表中应用 Claude 的命令优先级规则。 |
| `${CLAUDE_SESSION_ID}` | Claude Code 的会话 ID | Codex 线程的 ID | 完成于 2026-11-17（`0d118bdf09`）。**保持现有覆盖。** | **部分目标。** 为 jjcn 自有的会话使用稳定且兼容 Claude 的会话标识。 |
| Codex 自有插件格式中的插件命令 | 不适用 | 这类插件会保留 Codex 安装时由其命令生成的技能；Claude Code 插件的命令永远不会被复制 | 完成于 2026-11-18（`c58a3409c6`）。**保持现有覆盖。** | **部分目标。** 通过 jjcn 的插件加载器和命令注册表同时支持两种插件格式。 |
| 模型能看到的技能列表大小 | 上下文窗口的 1%（`SLASH_COMMAND_TOOL_CHAR_BUDGET`），每个条目的 `description` 和 `when_to_use` 截断到 1,536 个字符 | Codex 为其技能列表使用自己的预算 | 完成于 2026-11-17（`aac85b1fcf`）。**保持现有覆盖。** | **部分目标。** 针对受支持的模型上下文大小应用兼容的预算。 |
| 随程序提供的技能 | Claude Code 随附的技能；较新版本新增了 `/code-review`（2.1.147，自 2.1.152 起支持 `--fix`）和 `/less-permission-prompts`（2.1.111） | Codex 自有的系统技能；其中没有 Claude Code 的技能 | 已完成（上游 Codex）。**保持现有覆盖。** | **部分目标。** 在能够维护的情况下，随程序提供等效的本地内置技能。 |
| 技能名称 | 在参考源码中，技能名称取文件夹的名称，frontmatter 中的 `name` 仅作为显示名称；文档则把 `name` 描述为输入时使用的名称；较新版本会忽略长度超过 256 个字符（2.1.292）或包含 `<`、`>`、隐藏字符、改变文字方向的字符或类空白字符的 `name`，也不提供文件夹名称中含有这些字符的技能（2.1.299） | 技能名称取 frontmatter 中的 `name`，没有 `name` 时取文件夹名称。技能的 `name` 与文件夹名称不同时，在 Codex 中通过 `/<name>` 调用。长度和上述字符都不做检查 | 完成于 2026-11-17（`2471894159`）。**保持现有覆盖。** 文档没有列出它称为隐藏字符或类空白字符的具体字符，因此无法仅凭文档匹配这项检查。 | — |
| 模型自行调用的技能 | 模型使用技能名称和参数调用 `Skill` 工具，并得到按 `/<name> <args>` 展开后的技能 | 开启 Claude 工具集时行为相同。`Skill` 接受 `skill` 和 `args`，拒绝带有 `disable-model-invocation` 的技能，也拒绝不是本机文件的技能；它返回 `Launching skill: <name>`，并将展开后的文本放在结果中，而 Claude Code 会把这段文本作为一条独立消息添加。关闭工具集后没有可用的 `Skill` 工具，模型会用 shell 命令读取 `SKILL.md`，而不会展开任何内容 | 完成于 2026-11-20（`f987126bd2`）。**留给 jjcn。** 关闭 Claude 工具集后，没有可提供的 `Skill` 工具。要展开模型自行读取的技能，还需要轮次循环。 | **部分目标。** 在受支持的会话模式和技能来源下提供等效的调用。 |
| `Skill(<name>)` 权限规则 | 技能名称，或用 `<name>:*` 表示前缀；较新版本还会匹配技能的别名和显示名称，并且 `Skill(anthropic-skills:*)` 和 `Skill(claude-ai:*)` 只匹配从 claude.ai 同步的技能（2.1.282、2.1.283） | 开启 Claude 工具集后，支持精确的本地名称，以及 `Skill(name *)` 或 `Skill(name:*)` 前缀。前缀在命名空间边界处匹配。保留的云端前缀不会匹配本地技能 | 完成于 2026-11-20（`f987126bd2`）。完成于 2026-11-22。**P0 部分完成。** 本地前缀匹配 | **部分目标。** 当技能元数据提供别名和显示名称时进行匹配，并在受支持的情况下区分已同步的技能。 |
| 技能文本中的 `${CLAUDE_EFFORT}`，以及通过 `Skill` 工具调用内置命令 | Claude Code 会填入当前推理强度（effort，2.1.120），并通过 Skill 工具提供部分内置命令（2.1.108） | 如果模型提供了推理强度，被调用的技能会获得当前步骤实际生效的推理强度。技能文本中还会得到与钩子相同的项目目录。`Skill` 工具提供本地技能 | 完成于 2026-11-22。**P1 部分完成。** 技能文本展开 | **部分目标。** 在提供普通技能的同时，提供受支持的内置命令。 |
| 从提示符退出 | `exit`、`quit`、`:q`、`:q!`、`:wq`、`:wq!`、`/exit` 或 `/quit` 单独输入时（忽略前后空格）会直接退出，即使有一轮正在运行也会退出，而不会被发送或排队。当有任务在运行时，较新版本会先弹出 `Background work is running` 对话框询问，其中会指明正在运行的任务，并提供停止任务并退出或将会话转到后台的选项 | 在 TUI 中，这些词具有相同效果，即使设置了 `CCN_CLAUDE_COMPAT=0` 也是如此；Codex 自身原先只支持 `/exit` 和 `/quit`，并会把它们排在正在运行的一轮之后。没有任务运行时，它会立即退出。使用嵌入式应用服务器（默认）时，在其他情况下会弹出一个对话框，列出退出时将停止的内容（正在进行的轮次、其他会话和子代理、侧边对话、后台终端），并提供“停留”或“退出并停止任务”两个选项；使用本地守护进程时，如果有一轮正在运行，则会出现 Codex 自己的菜单（取消这一轮、将其转到后台运行，或停止并退出） | 完成于 2026-11-20（`3ff4bc95e1`）。**保持现有覆盖。** | — |
| 提示词开头出现多个技能（`/skill-a /skill-b <text>`） | 较新版本（2.1.199）会加载开头列出的每个技能，最多 5 个 | 只有第一个技能会展开，该行其余内容（包括其他技能名）都作为它的参数 | 完成于 2026-11-17（`0d118bdf09`）。**留给 jjcn。** TUI 和请求路径都只接受一个位于开头的技能；要支持多个技能，两者都需要修改。 | **完整目标。** 与 Claude 在链式调用、展开和参数边界方面保持一致。 |
| 会话运行期间发生变化的技能 | 技能文件发生变化时会重新加载；较新版本只响应 `.md` 文件的变化（2.1.144），且不会查看 `.trash`（2.1.314） | 当 `.md` 文件、文件夹或技能根目录发生变化时，Codex 的应用服务器会重新加载这些技能；其他文件，以及根目录下隐藏文件夹、`__pycache__` 或 `node_modules` 中的任何内容（如 `.trash`、`.pixi`），都不计入。在 Linux 上，这些文件夹同样不会被监视，因此它们的目录不会占用文件监视句柄；在 macOS 和 Windows 上，每个根目录由一次监视覆盖 | 完成于 2026-11-21。**保持现有覆盖。** 文件夹本身的变化仍然计入，因为删除技能文件夹时，可能只会报告文件夹的变化；在 macOS 和 Windows 上，系统会整体监视每个根目录，隐藏文件夹中的变化在到达时会被略过。 | **完整目标。** 在技能刷新时机和会话行为上与 Claude 保持一致。 |
| 工作目录下各级目录中的 `.claude/skills` | 启动时不加载；某个目录或其下的文件首次被读取或编辑时才查找，查找范围包括从该目录一直到工作目录的各级目录，除非 git 忽略该目录；找到后保留到本会话结束；较新版本会把与其他技能重名的技能称为 `<dir>:<name>`（2.1.178），排除 `~/.claude/plugins` 中的技能（2.1.321）和 `--plugin-dir` 插件中的技能（2.1.325），并且在开启 Bash 沙箱时，只从会话启动时所在的位置加载这些技能（2.1.319） | 查找方式相同，但项目被标记为不受信任时不会查找；查找发生在一次处理其中文件的工具调用之后（这类文件会触发按需规则），`~/.claude/plugins` 中的技能会被排除，并从下一次模型请求起作为项目技能列出。如果技能名称与其他技能重复，则按相对于工作目录的目录来命名（`apps/web:deploy`，完成于 2026-12-01）。TUI 的斜杠弹出列表不会显示这些技能（`$<name>` 和 `Skill` 工具可以找到）；Codex 的沙箱也不会改变它们的查找位置 | 完成于 2026-11-21。**留给 jjcn。** 剩余部分涉及沙箱以及 Claude Code 自身进程的插件目录。 | — |
| `user-invocable: false` | 从斜杠菜单中隐藏该技能，输入 `/<name>` 时不会运行它；模型仍然可以使用它；对于带有该字段的技能，只有字面值为 `true` 时才保持可由用户调用 | TUI 中的行为相同，它会从技能的 `SKILL.md` 读取该字段，因此技能不会出现在斜杠弹出列表中，输入 `/<name>` 会被视为未知命令。`$<name>` 仍会附加该技能；在远程应用服务器上，TUI 无法读取其文件，因此所有技能都被视为可由用户调用 | 完成于 2026-11-21。**留给 jjcn。** 远程应用服务器需要该标志出现在协议的技能元数据中。 | **完整目标。** 在所有用户调用路径和客户端模式中应用该标志。 |
| `argument-hint` | 输入 `/<name> ` 后作为提示显示在输入框中；被 YAML 读成列表的值（`[topic: foo \| bar]`）会转换为文本。带有 `arguments` 的技能会在输入以空格结尾时，显示仍需输入的名称（`[environment] [tag]`） | 在 TUI 的斜杠弹出列表中显示在技能名称之后（`/deploy <environment>`），内容从技能的 `SKILL.md` 读取，列表或映射按原样显示；输入 `/<name>` 和一个空格后，它会在输入框中灰显，并像 Claude Code 一样显示 `arguments` 中仍需输入的名称 | 完成于 2026-11-21；输入框中的部分完成于 2026-12-01。**保持现有覆盖。** | — |
| 技能 frontmatter 中的 `paths` | 在某个被其 glob（相对于工作目录，按规则中的 `paths:` 解读）匹配的文件得到处理之前，该技能不会出现在模型列表、`Skill` 工具和 `/` 菜单中；处理之后，会在本会话余下时间内持续提供该技能 | 对模型列表、`Skill` 工具和 `$<name>` 而言行为相同；会触发按需规则的文件也算作已处理。TUI 的斜杠弹出列表从一开始就会列出该技能 | 完成于 2026-11-21。**留给 jjcn。** TUI 的斜杠弹出列表需要会话的激活状态，而协议不携带该状态。 | **完整目标。** 在发现、补全和调用阶段一致地应用按路径激活。 |
| 技能 frontmatter 中的 `allowed-tools` | 它列出的工具和规则（可以是一段在括号外的空格和逗号处拆分的字符串，也可以是一个列表）在通过 `/<name>` 或 `Skill` 工具调用该技能的那一轮中无需询问即可运行；`${CLAUDE_SKILL_DIR}` 和 `${CLAUDE_PROJECT_DIR}` 会填入这些规则；deny 和 ask 规则仍然优先 | Claude 工具集也会为通过 `$<name>` 附加的技能遵守这些授权。适配器会在 Bash 规则中填入 `${CLAUDE_SKILL_DIR}`，并把主工作目录作为 `${CLAUDE_PROJECT_DIR}` 填入。deny 和 ask 规则仍然优先 | 完成于 2026-11-21。完成于 2026-11-22。**P0 部分完成。** 项目目录展开使用与钩子相同的目录。 | **部分目标。** 通过 jjcn 权限层对兼容的原生工具按作用域过滤。 |
| `context: fork`，以及 `agent`、`model` 和 `effort` | 填写参数后的技能文本会成为类型为 `agent` 的子代理的提示词（未指定 `agent` 时使用 `general-purpose`），并使用该技能的 `model` 和 `effort`；子代理的回答会以 `Skill "<name>" completed (forked execution).` 的形式返回，即使用户输入的是 `/<name>` 也是如此；其 `allowed-tools` 会在子代理中生效 | 通过 `Skill` 工具实现相同行为，具体会委派给 `Agent` 工具（因此仅在 Codex 的多代理工具开启时可用）；`model` 会经由 `ccn-config.toml` 的 `[hooks.models]` 映射为 Codex 模型，没有匹配条目时则省略。用户通过 `/<name>` 或 `$<name>` 调用的技能仍以内联方式运行，并且分叉执行的技能的 `allowed-tools` 不会在其子代理中获得授权 | 完成于 2026-11-21。**保持现有覆盖。** | **部分目标。** 使用受支持的代理和模型设置，对齐调用生命周期与后台行为。 |
| `skillOverrides`、`disableSkillShellExecution`、`disableBundledSkills` 和 `CLAUDE_CODE_DISABLE_BUNDLED_SKILLS`（较新版本） | 会生效 | `skillOverrides` 会在加载技能时应用：`"off"` 禁用技能，`"user-invocable-only"` 使模型无法调用它，`"name-only"` 只列出技能而不显示描述；插件的技能不受影响。`disableSkillShellExecution` 不会产生任何变化，因为 Codex 从不运行技能中的命令；Codex 没有随附的 Claude Code 技能，因此 `disableBundledSkills` 和 `CLAUDE_CODE_DISABLE_BUNDLED_SKILLS` 没有可关闭的对象 | 完成于 2026-12-01（`"name-only"` 取自文档摘要）。 | — |

如果要让 Codex 完全隐藏某个 Claude Code 技能（该技能只在 Claude Code 中才有意义，或者与某个 Codex 技能重复），可以在 `config.toml` 中将其禁用：

```toml
[[skills.config]]
name = "<SKILL_NAME>"
enabled = false
```

即使 `CCN_CLAUDE_COMPAT=0`，`/<name>` 也同样可用，因为这样的名称此前会报错。此时只会关闭技能文本的展开，用户和项目的命令则与技能一同被排除在外。

### 钩子

Codex 的钩子引擎与 Claude Code 的 `hooks` 键结构相同，因此设置文件中的钩子会按原样运行。差异如下：

| 行为 | Claude Code | Codex | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| `CLAUDE_CODE_ENTRYPOINT` | 由启动它的方式设置（`cli`、`claude-vscode`、`sdk-ts` 等），没有任何启动方式时设为 `sdk-cli` | TUI 中为 `cli`，`codex exec` 下为 `sdk-cli`（与 `claude -p` 相同），IDE 中为 `claude-vscode`；模型启动的子代理会沿用其所在进程的值（完成于 2026-12-01）；其他会话（审查、压缩、MCP 和自定义客户端）则没有该值 | 完成于 2026-11-17（`df06fbae01`）。**保持现有覆盖。** 其余会话在 Claude Code 中没有可命名的对应项。 | — |
| 输入中的 `session_id` | Claude Code 的会话 ID | Codex 的线程 ID | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** | **部分目标。** 为 jjcn 拥有的会话使用稳定的、兼容 Claude 的会话标识。 |
| 工具名称，Claude 工具集关闭时 | Claude Code 的工具 | Codex 的工具，凡 Claude Code 有对应名称的，就沿用该名称：shell 命令为 `Bash`；`apply_patch` 同时匹配 `Write` 和 `Edit`，`spawn_agent` 匹配 `Agent` 和 `Task`，`request_user_input` 匹配 `AskUserQuestion`（其输入包含相同的 `questions[].question`），`update_plan` 匹配 `TodoWrite`。钩子的输入保留 Codex 的名称和 Codex 的输入（shell 命令为 `{"command": ...}`）。`Read`、`Grep`、`Glob`、`WebFetch` 和 `WebSearch` 没有对应的 Codex 工具，永远不会匹配 | 完成于 2026-11-17（`df06fbae01`）。**保持现有覆盖。** | **部分目标。** 在原生工具提供等价输入的地方扩展带类型的别名映射。 |
| 工具名称，Claude 工具集开启时 | Claude Code 的工具 | 使用相同的名称，并采用 Claude Code 的输入和 `tool_response`（见“完全兼容”）；此时，Codex 自己的 `hooks.json` 中匹配 `exec_command` 或 `apply_patch` 的钩子不会为这些工具运行 | 完成于 2026-11-17（`c14ae9210a`）。**保持现有覆盖。** | **部分目标。** 在 jjcn 分发器中为受支持的原生钩子名称和 Claude 钩子名称保留并行路由。 |
| `Notification` | 在出现权限提示（`permission_prompt`）、空闲提示（`idle_prompt`，在响应后约 60 秒，且用户此后未输入、也没有后台代理仍在运行时发送）、`auth_success`、MCP 征询（`elicitation_dialog`、`elicitation_complete`、`elicitation_response`；较新版本还有 `elicitation_url_dialog`）、较新版本中的 `agent_needs_input`（后台会话开始等待用户）以及其他通知时发送；会在桌面通知之前等待其完成 | 在 Codex 向用户请求以下内容时发送：批准某条命令（`permission_prompt`，消息为 `Codex needs your permission to use Bash`）、批准某个补丁（`... to use apply_patch`）或批准更多权限（`... to use request_permissions`），以及 MCP 征询（`elicitation_dialog`，若为 URL 则为 `elicitation_url_dialog`）。`elicitation_response` 在征询的答复返回服务器时发送（完成于 2026-12-01）。子代理的提示，以及它的 `request_user_input`（完成于 2026-12-01），则改用 `agent_needs_input`，并以该代理的昵称（或角色）作为 `title`。`idle_prompt`（消息为 `Codex is waiting for your input`）会在未被中断的一轮结束 60 秒后，于 TUI 和 IDE 中发送，除非又开始了另一轮或仍有子代理在运行；只输入而不发送不会推迟它，因为 Codex 只看到已发送的内容。不等待其完成 | 完成于 2026-11-21。**留给 jjcn。** `idle_prompt` 和其他通知需要 TUI 与核心所没有的计时器和事件。 | **部分目标。** 添加受支持的通知事件及匹配的载荷。 |
| `Notification`、`PostToolUseFailure`、`StopFailure`：处理程序类型 | Notification 和 StopFailure 支持 command、HTTP 和 MCP 工具处理程序。PostToolUseFailure 还支持 `prompt` 和 `agent` 处理程序 | 从 Claude 设置加载的钩子会运行相同的类型。HTTP 钩子使用配置的 URL 和请求头策略。这些处理程序在 `/hooks` 列表之外运行 | 完成于 2026-11-22。**P1 部分完成。** 基于设置的分发。 | **部分目标。** 在钩子界面中列出这些处理程序，并在其他受支持的来源中应用相同的分发。 |
| 用于 `PostToolUseFailure`、`PermissionDenied`、`TaskCreated`、`TaskCompleted` 和 `TeammateIdle` 的 `prompt` 和 `agent` 处理程序 | 使用各事件的上下文运行 | PostToolUseFailure 使用现有的判定器，并将其理由与工具错误一起交给模型 | 完成于 2026-11-22。**P0 部分完成。** 针对 PostToolUseFailure。 | **部分目标。** 按文档给出的上下文分发其余四个事件。 |
| 用于 `PostCompact` 的 `compact_summary`、用于 `SessionStart` 的 `agent_type`；`PermissionRequest` 的 `permission_suggestions` 所建议的内容；较新版本中的 `effort.level`（2.1.133，钩子环境中还提供 `$CLAUDE_EFFORT`）、用于 `PostToolUse` 和 `PostToolUseFailure` 的 `duration_ms`（2.1.119）、用于 `Stop` 和 `SubagentStop` 的 `background_tasks` 和 `session_crons`（2.1.145），以及用于 `SessionStart` 的恢复会话陈旧度和重新缓存成本（2.1.251） | 会出现在输入中 | 本地响应压缩会将其生成的纯文本 `compact_summary` 提供给本地的 Claude 钩子。Codex 发送空的 `permission_suggestions` 数组 | 完成于 2026-11-22。**P0 部分完成。** 添加了可用的本地压缩摘要。 | **部分目标。** 添加受支持的代理和模型元数据、执行耗时、后台任务与调度状态，以及权限建议。 |
| `PostToolUseFailure` | 在工具调用失败时发送 | 相同，`error` 设为出错内容；`is_interrupt` 始终为 `false`，因为被取消的调用不会运行钩子。对于失败的 shell 命令，Codex 自己的 `PostToolUse` 钩子仍会运行 | 完成于 2026-11-17（`df06fbae01`）。**保持现有覆盖。** 在 Codex 中，被取消的调用不会运行钩子，因此 `is_interrupt` 没有其他可表示的情况。 | **完整目标。** 通过工具生命周期报告中断和其他已定义的失败。 |
| `StopFailure` | 在一轮因 API 错误结束时发送，`error` 为 `rate_limit`、`billing_error`、`authentication_failed`、`invalid_request`、`server_error`、`max_output_tokens`、`unknown` 之一（较新版本有更多类型），并包含 `last_assistant_message` | 在一轮因错误而非回答结束时发送，`error` 为 `rate_limit`、`billing_error`、`authentication_failed`、`invalid_request`、`server_error`、`unknown` 之一，`error_details` 为 Codex 显示的消息，并包含 `last_assistant_message`；找不到模型时归为 `invalid_request` | 完成于 2026-11-17（`df06fbae01`）。**保持现有覆盖。** 在 Codex 中，输出 token 耗尽不会让一轮以错误结束，因此没有 `max_output_tokens` 可报告。 | — |
| `if` 条件，当工具的输入没有可与规则内容匹配的对象时（例如 Claude 工具集关闭时，对 `apply_patch` 调用使用 `Edit(*.rs)`） | 钩子不运行：只对 `Bash`、`Read`、`Edit`、`Write`、`Glob`、`Grep` 以及形状与它们相同的输入匹配内容 | 钩子会运行并自行判断，这样守卫就不会无声地停止触发 | 完成于 2026-11-19（`358f5dc8ca`）。**保持现有覆盖。** | **部分目标。** 在分发器拥有结构化文件数据的地方，将钩子条件应用于原生编辑输入。 |
| `type: "prompt"` 和 `type: "agent"`：使用哪个模型 | 处理程序的 `model`，或一个小而快的 Claude 模型；较新版本（2.1.330）在 `prompt` 钩子的 `model` 中接受别名 `haiku` 和 `sonnet`，并在所指模型不可用时回退到会话的模型（2.1.300） | 处理程序的 `model` 指定的是 Claude 模型，Codex 无法运行。`ccn-config.toml` 的 `[hooks.models]` 指定由哪个 Codex 模型代替它进行判定：先取名称完全相同的条目，否则取名称包含于该模型名称中的最长条目（`haiku` 覆盖 `claude-haiku-4-5`），名称比较不区分大小写。没有 `model` 的处理程序取 `default` 条目。若没有匹配的条目，则忽略 `model`，由会话自身的模型判定；当条目指定的模型无法使用时（请求失败，或没有给出回答），也由会话自身的模型判定一次。别名按相同方式查找，因此 `haiku` 和 `sonnet` 条目可为别名服务 | 完成于 2026-11-21。**保持现有覆盖。** | **部分目标。** 通过已配置的提供商解析钩子模型别名。 |
| `type: "prompt"`：请求 | 一次请求，不启用思考，回答受 JSON schema 约束；不运行任何工具 | 一次不带工具的请求，回答受 JSON schema 约束，采用模型支持的最低推理强度，而该强度并不总是 none | 完成于 2026-11-20（`d7bc2a1b13`）。**保持现有覆盖。** | **部分目标。** 使用受支持的模型控制项匹配判定请求和结果的结构。 |
| `type: "agent"`：验证器 | 使用会话的工具运行自己的循环（子代理、Plan 模式或提问时没有工具），不启用思考，采用从不询问的权限模式：任何规则都不允许的调用都会被拒绝。其提示会指明对话记录文件 | 一个具有只读权限且不请求批准的子会话。它每一步都携带 Codex 的完整工具定义，启动也需要一点时间，因此它更适合每轮运行一次的 `Stop`，而不是每次工具调用都会触发的事件。其内部不会运行 `prompt` 或 `agent` 钩子 | 完成于 2026-11-19（`57b49d1405`）。**保持现有覆盖。** | **部分目标。** 在保留只读策略的前提下，为验证器代理提供独立的生命周期和匹配的工具集。 |
| `type: "agent"`：上限 | 50 轮 | 发起 50 次未得到回答的工具调用后，它会被结束且不会阻塞；一轮中同时发起多次调用，在这里会计为多次 | 完成于 2026-11-20（`d7bc2a1b13`）。**保持现有覆盖。** | **部分目标。** 匹配受支持的验证器轮次上限和已定义的超时结果。 |
| `type: "http"`：网络路径 | 启用沙箱时，经 Claude Code 的沙箱网络代理 | 直接从 Codex 发出，不经过 Codex 的沙箱网络代理 | 完成于 2026-11-19（`57b49d1405`）。**保持现有覆盖。** | **部分目标。** 按当前生效的网络策略应用受支持的 HTTP 钩子路由。 |
| 反复阻塞的 `Stop` 钩子 | 较新版本会在钩子连续 8 次让该轮继续之后，覆盖下一次阻塞，并在每次工具调用后重新计数（`CLAUDE_CODE_STOP_HOOK_BLOCK_CAP`）；参考源码中没有此上限 | 它最多可以连续 8 次阻止一轮结束；下一次阻塞不会生效，并会给出警告。这个数字是固定的 | 完成于 2026-11-19（`d3e0b4a47f`）。**保持现有覆盖。** | **完整目标。** 匹配重复 Stop 钩子的行为和可配置的上限。 |
| 退出码 2 | 含义由事件决定：对 `PreToolUse`、`UserPromptSubmit`、`Stop` 和 `SubagentStop`，无论 stderr 中有什么，它都会阻塞，若 stderr 为空则以 `No stderr output` 作为原因；对 `PermissionRequest`，它不会生效，批准会继续（拒绝应为 `deny` 决策）；对 `PostToolUse` 和 `PostToolUseFailure`，由于工具已经运行，stderr 会交给模型；对 `SessionStart`、`Notification`、`StopFailure`、`SessionEnd` 等，stderr 只会显示出来 | 这些事件处理相同，只是 `Stop` 或 `SubagentStop` 钩子只有在向 stderr 写入原因时才会阻塞。对 `PermissionRequest`，该钩子会显示为失败，并注明退出码 2 在该事件中不表示拒绝 | 完成于 2026-11-21。**保持现有覆盖。** 剩余部分会改变一轮如何继续，这属于 jjcn 的范围。 | **完整目标。** 通过 jjcn 的钩子和批准生命周期，按事件应用退出码 2。 |
| 通过 `continue: false` 或 `stopReason`（`PreToolUse`），或通过 `interrupt`（`PermissionRequest`）给出的阻塞或拒绝 | 调用被拒绝；较新版本（2.1.296）还会结束该轮 | 调用被拒绝，但该轮继续；警告会说明哪些内容未被采纳 | 完成于 2026-11-21。**保持现有覆盖。** | **完整目标。** 为受支持的批准应用结束轮次和中断的输出字段。 |
| `type: "prompt"`：条件不满足 | 结束该轮，并显示原因。`agent` 钩子的阻塞方式与退出码 2 相同 | 两者都按命令退出码 2 对该事件的处理方式阻塞，因此会告知模型原因并让它继续 | 完成于 2026-11-19（`57b49d1405`）。**留给 jjcn。** 结束该轮需要轮次循环。 | **完整目标。** 按事件应用 `prompt` 判定和权限行为。 |
| 用于 `PermissionRequest` 的 `type: "agent"` | 不运行；`prompt` 处理程序会运行，且不满足的条件不产生效果 | 运行；与 `prompt` 处理程序一样，不满足的条件不产生效果，因为退出码 2 不会拒绝权限请求 | 完成于 2026-11-19（`57b49d1405`）；不产生效果的行为完成于 2026-11-21。**保持现有覆盖。** | **完整目标。** 让受支持的 `agent` 判定参与 `PermissionRequest`。 |
| `disableAllHooks` | 取设置文件合并后的值，后一个文件的 `false` 会撤销前一个文件的 `true`；托管设置中的钩子保持开启，除非这些设置将它们关闭 | 三个文件中任意一个出现 `true` 都会关闭所有钩子 | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** | **完整目标。** 按 Claude 的作用域优先级应用 disableAllHooks。 |
| 作为正则表达式的 `matcher` | JavaScript 语法 | Rust 的 `regex` 语法：不支持环视和反向引用 | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** | **完整目标。** 在有界匹配范围内支持 Claude 钩子匹配器使用的正则表达式特性。 |
| `SessionEnd` | `reason` 为 `clear`、`resume`、`logout`、`prompt_input_exit` 或 `other`；钩子获得 1.5 秒（`CLAUDE_CODE_SESSIONEND_HOOKS_TIMEOUT_MS`） | `reason` 始终为 `other`；钩子获得 1 秒，或按各自的 `timeout` 最多 3 秒 | 完成于 2026-11-17（`80c1279420`）。**留给 jjcn。** 这些原因需要 TUI 和核心说明会话为何结束。 | **完整目标。** 在各退出路径上匹配 SessionEnd 的原因和超时处理。 |
| 输入中的 `model` 和 `turn_id` | `SessionStart` 有 `model`；没有 `turn_id` | 大多数事件有 `model`；属于某轮的事件还有 `turn_id`，即 Codex 该轮的 ID | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** 这些字段比 Claude Code 提供的更多；不读取它们的钩子不受影响。 | — |
| 位于 Claude Code 沙箱下的命令处理程序 | 启用沙箱时，在关闭网络、开放文件系统的情况下运行 | 在 Codex 的沙箱之外运行 | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** | **部分目标。** 通过 jjcn 支持的沙箱和批准路径运行钩子。 |
| `PreCompact` 钩子输出的内容 | 添加到摘要的指令中，每个钩子的文本在 10,000 个字符处截断并加上标记 | Codex 自己编写摘要时相同；模型提供商执行的压缩（远程压缩）没有可加入这些内容的指令 | 完成于 2026-11-21。**保持现有覆盖。** | **部分目标。** 将钩子输出传入接受指令的压缩流程。 |
| `CLAUDE_ENV_FILE` | 用于 `SessionStart`、`Setup`、`CwdChanged` 和 `FileChanged`：一个文件，其文本会在之后每条命令之前运行 | 用于 `SessionStart`，因为 Codex 没有这些事件中的其他事件；文件中的赋值（`NAME=value`、`export NAME=value`，以及 `export -p` 打印出的 `declare -x NAME=value`）会加入该会话后续命令（`exec_command`，以及建立在其上的 `Bash`）的环境。值按 shell 的读取方式解析，包括引号和 `~`，其中 `$NAME` 和 `${NAME}` 取自命令的环境，因此 `export PATH="$PATH:./node_modules/.bin"` 会向该命令的 `PATH` 添加内容；包含其他任何 shell 代码的行（其他命令、命令替换、`${NAME:-...}`）会被略去 | 完成于 2026-11-21。**留给 jjcn。** Codex 没有 `Setup` 或 `FileChanged` 事件可用于提供该文件。 | **完整目标。** 支持文档中描述的各事件环境文件行为。 |
| 输入中的 `permission_suggestions` 和 `custom_instructions` | 对 `PermissionRequest`，是 Claude Code 建议的规则更新；对 `PreCompact`，是随 `/compact` 给出的指令 | 存在：始终为空列表，且始终为 `null`，因为 Codex 两者都没有 | 完成于 2026-11-20（`f987126bd2`）。**保持现有覆盖。** | **完整目标。** 从批准请求中暴露真实的权限建议和可用的自定义指令。 |
| `CwdChanged` | 主对话中的 shell 命令改变工作目录时运行，带有 `old_cwd` 和 `new_cwd`；没有匹配器。它的钩子可以写入 `CLAUDE_ENV_FILE`，其中的变量会作用于后续命令，直到下一次变更将其清除；`watchPaths` 设置 `FileChanged` 监视的内容 | 当 Claude 工具集中的 `Bash` 改变了下一次调用开始时所在的目录时，行为相同；关闭工具集时，Codex 不跟随 `cd`，也不会运行任何内容。`watchPaths` 和 `systemMessage` 会被忽略 | 完成于 2026-12-01 | **部分目标。** `FileChanged` 和 `watchPaths`。 |
| `CLAUDE_CODE_SIMPLE` | 不运行任何钩子 | Claude Code 的设置文件或插件中的钩子都不运行；Codex 自己的钩子（`config.toml`、`hooks.json`）仍会运行 | 完成于 2026-12-01 | — |
| `command`、`http` 和 `mcp_tool` 处理程序上的 `onFailure` | 较新版本：`"block"` 会让失败、超时或无法启动的处理程序阻塞该操作，`"continue"` 则让操作继续（`command` 和 `http` 从 2.1.295 起支持，`mcp_tool` 从 2.1.328 起支持） | 相同：使用 `"block"` 时，无法启动、超时、失败（HTTP 错误、MCP 失败）、退出码不是 0 或 2，或打印无法解析的 JSON 的处理程序，都按其退出码为 2 处理（对 `PermissionRequest` 即拒绝）；不适用于 `Stop`、`SubagentStop` 或在后台运行的处理程序。MCP 工具在 `PreToolUse` 和 `UserPromptSubmit` 上的非空回答不计为失败 | 完成于 2026-12-01 | — |

这里的 `prompt` 和 `agent` 路径尚未用真实模型运行过。已测试的内容包括处理程序的读取方式、判定如何转换为钩子的结果，以及模型映射。这两类钩子可能对每次工具调用都运行，因此值得在 `[hooks.models]` 中至少将 `default` 和 `haiku` 映射到一个小型 Codex 模型。

### Claude 工具集

Codex 有一个开关，开启后，模型不再使用 Codex 自己的工具，而改用 Claude Code 自带的工具，这样，模型就能用自己熟悉的工具工作，Claude Code 配置中的钩子匹配器和工具名也能一一对应。该开关默认关闭；可在 `$CODEX_HOME/ccn-config.toml` 中开启（参见“本 fork 专属设置”）：

```toml
[claude]
tools = true
```

`CCN_CLAUDE_COMPAT=0` 会再次关闭它，并同时关闭其余兼容功能。

Claude 工具是 Codex 工具之上的一层薄封装。每个工具接收 Claude Code 的参数和工具描述，把工作交给它所替代的 Codex 工具，再把 Claude Code 的结果文本返回给模型。执行仍由 Codex 负责：审批提示与策略、沙箱、命令规则、事件、TUI 以及该轮次的 diff，全部沿用 `exec_command` 和 `apply_patch` 的机制。只有当 Codex 工具完全没有对应能力时，这一层才会补充 Claude Code 的功能；Claude Code 的权限规则就是其中之一（参见下文“权限规则”）。

各个工具的实现方式如下：

| Claude 工具 | 替代 | 交给 Codex 的部分 | 由这一层补充的部分 | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- | --- |
| `Bash` | `exec_command` | 运行命令（带超时的一次性执行；`run_in_background` 作为保持运行的进程；`interactive` 在终端中运行）、shell、审批、沙箱、命令规则、输出截断、事件，以及 Guardian 对已记录调用的审查（按它转交的 `exec_command` 调用进行） | 参数（`command`；以毫秒计的 `timeout`，默认 2 分钟，最多 10 分钟；`description`；`run_in_background`；`dangerouslyDisableSandbox`，发送为 `sandbox_permissions: "require_escalated"`，并以 `description` 作为理由）；结果文本（输出经裁剪，命令失败时包含 `Exit code N` 与输出，无输出时为 `(Bash completed with no output)`）；`cd` 留下的工作目录会延续到下一条命令。`exec_command` 有而 Claude Code 没有对应项的参数，仅在该轮次向 `exec_command` 提供时才会加入：`interactive`（在终端中运行且调用立即返回的进程，供 `write_stdin` 输入）、`prefix_rule`（随审批一并提议的命令规则）、`additional_permissions`（仅针对本次命令的沙箱权限，不能与 `dangerouslyDisableSandbox` 同时使用）和 `environment_id`（由该轮次的哪个环境执行）；描述中还会加入 `exec_command` 的 Windows 指引；钩子会收到命令运行所在目录，作为 `cwd`；代码模式脚本会收到 `tool_response`，其中包含 `exit_code` 以及 `stdout` 中收集到的全部输出（仅受 `BASH_MAX_OUTPUT_LENGTH` 限制）；无法启动的命令报告为 `Bash failed: ...`；Guardian 会将 `Bash` 调用按其代表的 shell 调用进行分类和评分 | 完成于 2026-11-17（`c14ae9210a`）；工作目录完成于 2026-11-20（`897f7f4914`）；`exec_command` 的参数、Windows 指引和 Guardian 的审查完成于 2026-12-07。**保持现有覆盖。** | **部分目标。** 通过 jjcn 执行器覆盖任务句柄、通知与超时生命周期。 |
| `Read` | `view_image` | 在该轮次的沙箱下，通过执行器文件系统读取；图片（`png`、`jpg`、`jpeg`、`gif`、`webp`）交给 `view_image` | 参数（`file_path`、`offset`、`limit`、`pages`、`allow_large`）、从 1 开始的 `N<TAB>line` 编号、未指定 `limit` 时的 256 KB 限制、25,000 token 限制、拒绝读取二进制文件和目录、空文件与短文件提醒、“文件不存在”消息；Notebook 逐单元格读取；PDF 逐页处理，使用 poppler 的 `pdftoppm` 和 `pdftotext`；当轮次有多个环境时支持 `environment_id`，与 `Bash` 相同；该轮次的 `view_image` 提供 `detail` 时支持该参数（按原始分辨率读取图片） | 完成于 2026-11-17（`c14ae9210a`）；Notebook 和 PDF 完成于 2026-11-20（`897f7f4914`）；环境和 `detail` 完成于 2026-12-07。**保持现有覆盖。** | **部分目标。** 覆盖当前启用的提供商所支持的其余文件格式和大小处理行为。 |
| `Write` | `apply_patch` | 以补丁形式写入：审批、沙箱、补丁事件、该轮次的 diff，以及 Guardian 对已记录调用的审查（按它将要应用的补丁进行） | 参数（`file_path`、`content`）、现有文件须先读取且此后未被修改的规则、消息；当轮次有多个环境时支持 `environment_id`，与 `Bash` 相同 | 完成于 2026-11-17（`c14ae9210a`）；环境和 Guardian 的审查完成于 2026-12-07。**保持现有覆盖。** | **完整目标。** 通过 jjcn 的文件与审批管线匹配直接写入的结果和编码行为。 |
| `Edit` | `apply_patch` | 以补丁形式写入，与 `Write` 相同 | 参数（`file_path`、`old_string`、`new_string`、`replace_all`）、精确匹配（找不到，或在未指定 `replace_all` 时找到多处，都会被拒绝）、先读取规则、消息；`environment_id` 与 `Write` 相同 | 完成于 2026-11-17（`c14ae9210a`）；环境和 Guardian 的审查完成于 2026-12-07。**保持现有覆盖。** | **完整目标。** 通过 jjcn 的文件管线匹配文件编辑输出和补丁语义。 |
| `Glob` | 无（随 `Bash` 一起提供） | 列出文件并排序，通过 `exec_command` 以 `rg --files --glob <pattern> --sort=modified --no-ignore --hidden` 执行（沙箱、审批、命令规则、事件）；目录检查通过执行器文件系统完成 | 参数（`pattern`、`path`）、绝对路径模式会拆分为所在目录和剩余部分、前 100 个文件及截断提示、工作目录内的路径会缩短显示、`No files found`、“目录不存在”和“不是目录”消息；当轮次有多个环境时支持 `environment_id`，与 `Bash` 相同 | 完成于 2026-11-18（`092e61dcc8`）；环境完成于 2026-12-07。**保持现有覆盖。** | — |
| `Grep` | 无（随 `Bash` 一起提供） | 搜索，与 `Glob` 一样，通过 `exec_command` 执行一条 `rg` 命令；匹配的文件随后排序，最新的在前；路径检查通过执行器文件系统完成 | 参数（`pattern`、`path`、`glob`、`type`、`output_mode`、`-i`、`-n`、`-A`、`-B`、`-C`、`context`、`multiline`、`head_limit`、`offset`）、Claude Code 的 ripgrep 参数（包含隐藏文件、排除 VCS 目录、`--max-columns 500`）、`head_limit`（默认 250，设为 0 表示全部）、`offset` 与分页提示、缩短后的路径、各输出模式的文本（`Found N files`、`No matches found`、`Found N total occurrences across M files.`）、“路径不存在”消息；当轮次有多个环境时支持 `environment_id`，与 `Bash` 相同 | 完成于 2026-11-18（`092e61dcc8`）；环境完成于 2026-12-07。**保持现有覆盖。** | — |
| `WebSearch` | `web.run`（独立搜索） | 搜索本身、其后端和设置（`web_search` 模式、位置、过滤器）、其事件及 TUI | 参数（`query`，至少 2 个字符；`allowed_domains`，作为搜索的域名过滤器发送；`blocked_domains`，作为查询中的 `-site:` 运算符发送；两者不能同时使用）、带 Claude Code 来源提醒的结果文本 | 完成于 2026-11-18（`5e56c5502a`）。**保持现有覆盖。** | **部分目标。** 在搜索后端支持的情况下使用等价的结果结构和过滤器。 |
| `WebFetch` | 无（新增） | 请求通过 `exec_command` 以 `curl` 命令发出：沙箱、托管网络代理及其主机审批、命令规则、审批提示、事件；对 `prompt` 的回答由会话的模型客户端生成 | 参数（`url`、`prompt`）、URL 检查（最多 2000 个字符、不含凭据、主机名含点）、HTTP 升级为 HTTPS、同站重定向（增加或去掉 `www.`）最多跟随 10 次、其他重定向按 Claude Code 的格式报告、10 MB 和 60 秒限制、HTML 转 Markdown、15 分钟缓存、发送给辅助模型的提示（采用 Claude Code 的引用规则和预先批准的文档主机）、结果文本；当轮次有多个环境时支持 `environment_id`，与 `Bash` 相同 | 完成于 2026-11-18（`5e56c5502a`）；环境完成于 2026-12-07。**保持现有覆盖。** | **部分目标。** 在已授权的执行器上，针对受支持的内容覆盖输出文件和结果处理。 |
| `TodoWrite` | `update_plan` | 列表作为计划发送：TUI 的计划展示、计划事件、Plan 模式下的拒绝 | 参数（由 `content`、`status`、`activeForm` 组成的 `todos`）、校验（两种形式均不能为空）、描述、结果文本；进行中的步骤显示其 `activeForm` | 完成于 2026-11-18（`bf914e9b33`）、`a965a5c156`。**保持现有覆盖。** | — |
| `AskUserQuestion` | `request_user_input` | 提问：TUI 的问题面板、提供它的模式、根线程规则、取消、记录的答案 | 参数（1-4 个 `questions`，每个包含 `question`、`header`；2-4 个 `options`，每个包含 `label` 和 `description`；以及 `multiSelect`）、唯一性校验、描述、结果文本（`"question"="answer"`，并带有 `user notes:`） | 完成于 2026-11-18（`bf914e9b33`）。**保持现有覆盖。** | **完整目标。** 在 jjcn 能跨客户端提供的情况下，支持 Claude 的完整输入 schema。 |
| `Agent` | `spawn_agent`（多代理 v1 或 v2，视该轮次使用哪一版） | 启动代理（角色、模型、深度和线程限制、沙箱继承、TUI 事件）、通过 Codex 的代理状态订阅等待（与 `wait_agent` 相同）、后台代理的完成通知；`subagent_type: "fork"` 对应 Codex 的完整历史 fork；该轮次是否向代码模式展示 `spawn_agent`，以及在其运行前如何审查它 | 参数（`description`、`prompt`、`subagent_type`、`model`、`effort`、`run_in_background`；多代理 v2 下的 `name`，即代理的任务名；`spawn_agent` 提供时的 `service_tier`；仅在 `spawn_agent` 提供模型覆盖时的 `model` 和 `effort`）、描述中列出各代理类型及其工具，以及角色文件所固定的模型和推理强度、`spawn_agent` 的模型列表和 `multi_agent_v2.usage_hint_text`、Claude Code 关于 fork 的章节、作为 Codex 默认角色的 `general-purpose`、Claude Code 对未知类型的消息、结果文本（代理的最终消息） | 完成于 2026-11-18（`bf914e9b33`）；fork、`name`、`service_tier` 和 `spawn_agent` 的设置完成于 2026-12-07。**保持现有覆盖。** | **部分目标。** 覆盖本地代理生命周期、团队协作和结果交付。 |
| `Skill` | 无（新增） | Codex 为该轮次列出的技能，从当前机器读取 | 参数（`skill`、`args`）、描述、拒绝情况（`Unknown skill: <name>`、`disable-model-invocation`）、与 `/<name> <args>` 相同的展开方式、结果文本 | 完成于 2026-11-20（`f987126bd2`）。**保持现有覆盖。** | — |

`write_stdin` 保留，用于读取后台命令的输出并将其停止。Codex 的其他代理工具（`wait_agent`、`send_input`、`close_agent` 等，或 v2 的 `send_message`、`followup_task`、`list_agents`）与 `Agent` 并存。其余所有 Codex 工具（托管的网页搜索、MCP 工具等）仍按原样提供。

以下工具的行为与 Claude Code 中的对应工具不同：

| 工具 | Claude Code | Codex | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| `Bash`：描述 | Claude Code 的描述，包含其沙箱设置以及提交和拉取请求的署名行 | Claude Code 关于提交和拉取请求的说明，遵循 `includeGitInstructions` 和 `attribution`，并用一段关于 Codex 沙箱的简短说明替代 Claude Code 的沙箱设置 | 完成于 2026-11-17（`c14ae9210a`）。Git 说明和署名完成于 2026-12-01（参见“设置”）。**保持现有覆盖。** 沙箱的说明来自 Codex，因为 Claude Code 的沙箱设置并不适用于它。 | — |
| `Read`：图片 | 会显示 | 需要支持图片输入的模型，并启用 Codex 的 `view_image` 功能 | 完成于 2026-11-17（`c14ae9210a`）。**保持现有覆盖。** | **部分目标。** 为受支持的模型匹配图片结果结构。 |
| `Bash`：工作目录 | 只要 `cd` 后仍位于项目目录、工作目录和 `additionalDirectories` 之内，这个工作目录就会延续到下一条命令（如果超出这些范围，下一条命令会重新从项目目录开始，并在结果末尾附上 `Shell cwd was reset to <dir>`）；失败的命令、后台命令和子代理的命令都不会改变它。文件工具的相对路径以及 `Glob` 和 `Grep` 的默认目录都以它为准 | 与 Claude Code 相同，但以会话的工作目录作为项目（不读取 `additionalDirectories`）。命令成功后会把自己的 `pwd -P` 结果写入一个专用文件；这段写入会在审批之后追加到命令中，因此审批提示、命令规则和 TUI 显示的都是原命令，沙箱则可以向这个文件写入。远程执行器上的命令不采用这一做法。命令结束时若仍在起始目录，则已延续的目录保持不变，这样同时发出的多个调用中，没有移动目录的调用就不会撤销另一个调用的 `cd`（Claude Code 从 2.1.321 起也是如此）。工具描述会说明目录何时延续；后台命令如果执行了 `cd`、`pushd`、`popd` 或 `chdir`，其结果末尾会附上 Claude Code 的 `Session cwd remains <dir>` 提示（2.1.311、2.1.210）。钩子输入中的 `cwd` 仍为会话的工作目录 | 完成于 2026-11-20（`897f7f4914`）；并行调用、描述和后台提示完成于 2026-11-21。**保持现有覆盖。** 项目就是会话的工作目录，因为 Codex 不认识其他项目目录。 | **完整目标。** 在 exec 生命周期中使用兼容 Claude 的项目和目录跟踪。 |
| `Read`：PDF | 不超过 10 页的 PDF 会作为文档整体发送；指定 `pages`（最多 20 页）时，或模型不支持 PDF 时，页面会用 poppler 的 `pdftoppm` 渲染为 100 dpi 的图片；超过 10 页且未指定 `pages` 的 PDF 会被拒绝 | Codex 的模型不接受 PDF 文档，因此页面始终按 Claude Code 的第二种方式渲染，每页旁边附上来自 `pdftotext` 的文本；不支持图片的模型只获得文本。需要 poppler-utils（缺少 `pdfinfo` 时无法得知页数，未指定 `pages` 的读取会取前 20 页）。钩子的 `tool_response` 为 `type: "parts"`，包含 `filePath`、`originalSize` 和 `count`，不含 `outputDir` | 完成于 2026-11-20（`897f7f4914`）。**保持现有覆盖。** | **部分目标。** 对接受相应文档输入的提供商，匹配页面媒体和文本响应结构。 |
| `MultiEdit` | 当前版本已移除 | 不提供 | 完成于 2026-11-17（`c14ae9210a`）。**保持现有覆盖。** | **部分目标。** 将旧版 MultiEdit 作为受支持的批量编辑路径上的可选别名处理。 |
| `Glob`、`Grep`：搜索程序 | Claude Code 自带的 ripgrep | 会话环境中的 `rg`。Codex 自己的发行包自带一份 `rg`，并将其加入 Codex 运行的每条命令的 PATH；从源码构建的 Codex 没有它，因此需要自行安装 ripgrep。缺少它时，这两个工具会失败，并给出相应提示 | 完成于 2026-11-18（`092e61dcc8`）。**保持现有覆盖。** | — |
| `Glob`、`Grep`：结果超过 1 MiB | ripgrep 的输出最多保留 20 MB；超过后停止 ripgrep，并丢弃最后一行（该行可能不完整） | 当命令在可写临时目录的 POSIX shell 下运行时，行为也相同。返回的输出在中途被截断时（Codex 保留开头和结尾各 512 KiB），搜索会再运行一次，并把结果写入临时目录下该工具专用目录中的一个文件；文件达到 20 MB 时停止 ripgrep（在 bash 下为 40 MB，因为 bash 以更大的块为单位计算限制）。在其他环境中，结果会丢失中间部分，因此计数和后续分页可能跳过结果 | 完成于 2026-11-21。**保持现有覆盖。** | **部分目标。** 对受支持的执行器，在配置的限制内保留搜索输出。 |
| `WebSearch`：结果 | 由模型提供商运行的 Anthropic 自己的搜索，每次调用最多 8 次搜索：链接和模型的评述 | Codex 的搜索输出被包装在 Claude Code 的文本中。`blocked_domains` 的效果取决于引擎对 `-site:` 的支持。只提供普通网页搜索，打开页面需要通过 `WebFetch` | 完成于 2026-11-18（`5e56c5502a`）。**保持现有覆盖。** | **部分目标。** 映射当前启用的搜索后端所暴露的过滤行为和结果字段。 |
| `WebFetch`：请求的发出方式 | 由 Claude Code 自身发出 | 在运行命令的机器上，通过 `curl` 命令（PowerShell 或 `cmd` 下为 `curl.exe`）发出，因此那里需要 `Bash` 和 `curl`。请求按会话的规则发出。如果沙箱允许网络，或存在托管网络代理（按主机允许、拒绝或询问），它就在沙箱内运行；否则会请求在沙箱外运行，即 `sandbox_permissions: "require_escalated"`，由 Codex 根据审批策略批准或拒绝（在 `never` 下会被拒绝）。审批中会显示 `curl` 命令，针对 `curl` 的命令规则也适用。curl 会把响应体写入一个文件，该文件位于 ccn 为每次请求在该机器的临时目录中创建的目录里（未指定临时目录时为 `/tmp`），该文件读回后会连同目录一起删除；如果该目录路径上已有内容，或沙箱不允许 curl 写入那里，响应体就通过命令输出传回，而命令输出只保留开头和结尾各 512 KiB | 完成于 2026-11-18（`5e56c5502a`）；超过 1 MiB 的响应体完成于 2026-11-21；专用目录完成于 2026-11-21。**保持现有覆盖。** | **部分目标。** 使用原生获取路径，并采用当前执行器的网络授权。 |
| `WebFetch`：对 `prompt` 的回答 | 单独的小型模型 | 会话的模型以低推理强度运行；其 token 不计入会话用量 | 完成于 2026-11-18（`5e56c5502a`）。**保持现有覆盖。** | **部分目标。** 映射到已配置的评判模型，并在提供商报告用量时计入其用量。 |
| `WebFetch`：缓存 | 15 分钟，整个进程共享 | 15 分钟，按会话保存；页面过期即被丢弃，即使后续没有获取请求也是如此 | 完成于 2026-11-18（`5e56c5502a`）；过期处理完成于 2026-11-21。**保持现有覆盖。** 如果缓存由进程共享，一个会话就会收到在另一个会话的网络沙箱下获取的页面。 | — |
| `WebFetch`：深层嵌套的页面 | 转换为 Markdown；较新版本（2.1.323）转换更快，内存占用更少 | 在异步线程之外转换；元素嵌套超过 1,000 层的页面会以纯文本给出，每个块一行，因为转换器每层递归一次 | 完成于 2026-11-21。**保持现有覆盖。** | **部分目标。** 在有界解析器内匹配更深文档的转换。 |
| `WebFetch`：表格 | 每个单元格都保留在各自的列中，空单元格也是如此（较新版本，2.1.323） | 空单元格、行表头（正文行中的 `<th>`）以及跨列单元格也如此：带 `colspan` 的单元格之后，会为它跨越的每个后续列补一个空单元格（最多 1,000 个，每页最多 10,000 个）。带 `rowspan` 的单元格会在下方各行中，为它在那里覆盖的每一列补一个空单元格（完成于 2026-12-01） | 完成于 2026-11-21。**保持现有覆盖。** 文档提到的每种表格转换均已完成。 | — |
| `LSP`：服务器 | 由已启用的插件声明的服务器（`.lsp.json`、`lspServers`），在首次编辑或查询其所处理的文件时启动；较新版本会在服务器崩溃后重启它（除非 `restartOnCrash` 为 false），等待它结束，等待时间为 `shutdownTimeout`，并接受 `transport: "socket"`，但所有服务器都通过 stdio 运行 | 读取相同的声明，并采用 Claude Code 的校验（未知字段或无效值会使该条目被排除，同时在日志中记录一行）。当 `LSP` 首次询问服务器处理的文件时，服务器会作为该程序在沙箱外的子进程启动，与 MCP 服务器类似，且运行在程序所在的机器上，因此远程环境中的文件会被拒绝。一组服务器服务于一个工作目录下的各会话（一个会话及其子代理）。已结束的服务器会在下一次调用时重新启动，最多重启 `maxRestarts` 次（未设置时为 3），无论 `restartOnCrash` 如何设置；最后一个使用它的会话结束时，服务器会被直接终止，因此 `shutdownTimeout` 无需等待；无论 `transport` 如何设置，都使用 stdio | 完成于 2026-11-30。**保持现有覆盖。** | **完整目标。** 通过 jjcn 的插件生命周期运行服务器，并支持优雅关闭。 |
| `LSP`：发送给服务器的文件 | `Edit` 和 `Write` 修改文件后会重新发送该文件 | 相同；关闭 Claude 工具集时，则针对 `apply_patch` 调用新增、更新或移动到的文件；发送发生在该调用的 `PostToolUse` 钩子运行之后，因此钩子格式化过的文件会以钩子处理后的状态发送。通过其他方式（`Bash`、用户编辑器）所做的修改，会在每次 `LSP` 调用和每次此类通知之前被发现。服务器收到过的每个文件都会与磁盘上的文件比较（修改时间和大小），发生变化时重新发送；已不存在的文件会被关闭 | 完成于 2026-11-30。**保持现有覆盖。** | — |
| 编辑后的诊断 | 每当 `Edit` 或 `Write` 修改语言服务器处理的文件时，会按需启动服务器，随后它报告的错误和警告会在下一次向模型发起请求时加入对话（`<new-diagnostics>`，显示为 `Found N new diagnostic issues`）。加入对话的内容只包括该文件自上次编辑以来尚未告知过的问题，最严重的在前，每个文件最多 10 条，一次最多 30 条；服务器设置中的 `diagnostics: false` 可以关闭此功能（较新版本） | 同样的通知，限制也相同，会在任一工具调用结束后、待服务器报告后加入对话。报告通常在编辑自身的工具结果发给模型之后才到达，因此模型会在下一次工具调用后收到通知；如果这次编辑是该轮次的最后一次工具调用，则要到下一轮次才会收到。服务器在后台收到编辑通知，因此启动缓慢不会拖住这次编辑。一组服务器服务于一个工作目录，因此一个会话可能收到由其子代理的编辑引起的问题。关闭 Claude 工具集时，由 `apply_patch` 调用涉及的文件替代 `Edit` 和 `Write` 所涉及的文件 | 完成于 2026-11-30。**保持现有覆盖。** | **完整目标。** 在下一次向模型发起请求时交付，即使之后没有工具调用也是如此。 |
| `LSP`：提供方式 | 延迟提供：语言服务器连接后，模型通过 `ToolSearch` 找到它 | 当正在使用的插件声明了语言服务器时直接提供，无论 Claude 工具集是否开启。关闭时，`LSP` 与 Codex 自己的工具并列，且不会为它读取 Claude Code 的权限规则，与此时的所有工具一样 | 完成于 2026-11-30。**保持现有覆盖。** | — |
| `LSP`：服务器发出的请求 | `workspace/configuration` 会以空设置回答；其他请求一律拒绝 | 相同，但 `client/registerCapability`、`client/unregisterCapability` 和 `window/workDoneProgress/create` 例外，这些请求会被确认，因为服务器会未经请求就发出它们，有些在被拒绝时会停止运行。模型调用放弃的请求会在服务器端取消，原因可能是达到时限（60 秒，除非 `requestTimeout` 另有规定），也可能是用户中断 | 完成于 2026-11-30。**保持现有覆盖。** | — |
| `TodoWrite`：提供方式 | 在无人参与的会话中提供（`claude -p`、SDK）；交互式会话则改用 `TaskCreate`、`TaskGet`、`TaskList` 和 `TaskUpdate`；较新版本（2.1.233）只向较旧的模型（Claude 3.x、Opus 4.0 至 4.7、Sonnet 4.0 至 4.6、Haiku 4.5）提供这些工具，除非设置了 `CLAUDE_CODE_ENABLE_TODO_TOOLS=1` | 始终提供，即使 Codex 自己的计划工具已关闭（`[tools.update_plan]` 默认关闭）；移除 `update_plan` 的工具策略也会移除它；不会检查模型，也不会读取 `CLAUDE_CODE_ENABLE_TODO_TOOLS` | 完成于 2026-11-18（`a965a5c156`）。**保持现有覆盖。** 这里的模型是 Codex 的模型，较新版本的模型列表并未列出它们，而且 Codex 没有可替代提供的任务工具。 | — |
| `Agent`：已作出回答的代理 | 保留 | 在多代理 v1 下，它会被关闭以释放线程：前台代理在回答返回后，或在调用被中断时关闭；后台代理在结束时关闭，其结果仍会加入对话。前台代理回答后，Codex 还会添加自己的完成通知 | 完成于 2026-11-18（`bf914e9b33`）；后台和被中断的代理完成于 2026-11-21。**保持现有覆盖。** | **完整目标。** 在 jjcn 的代理生命周期中保持已完成的代理句柄可恢复。 |
| `Write`、`Edit`：先读取文件 | 现有文件必须已被读取；较新版本会把对单个文件执行 `cat`、`head` 之类的操作视为读取，并允许较新的模型修改尚未读取但本可无需询问就读取的文件 | 始终要求先读取，且只有 `Read` 调用才算数 | 完成于 2026-11-17（`c14ae9210a`）。**保持现有覆盖。** | **完整目标。** 通过 jjcn 的文件状态应用 Claude 的先读后写和先读后改规则。 |
| `Read`：25,000 token 限制 | 按模型的 token 计数 | 按每 token 四字节估算，因此 token 密集的文件在 Codex 这边能通过，在 Claude Code 那边则不能 | 完成于 2026-11-17（`c14ae9210a`）。**保持现有覆盖。** | **部分目标。** 在提供商有分词器时使用它，并记录回退的估算方式。 |
| `Write`、`Edit`：恢复前读取过的文件 | 从转录记录中重新获知（`--resume`、`--continue`）：当时完整读取过的文件，或当时按其写入内容记录的文件；曾编辑过、凭恢复时磁盘上的内容识别的文件；以及从 2.1.212 起，使用 `offset` 或 `limit` 读取过的文件 | 从恢复（或 fork）的对话中重新获知：完整读取的文件依据读取返回的各行，写入的文件依据写入的内容，编辑的文件则依据把该次编辑重新应用到其先前内容上的结果；最后一次使用是带 `offset` 或 `limit` 的读取的文件，依据它当时的修改时间和大小来识别，会话历史会在该次读取时保存这些信息（较早版本没有保存）；如果编辑时并不知道文件的完整内容，则必须重新读取 | 完成于 2026-11-21。**保持现有覆盖。** Codex 从对话恢复，使用的就是对话中保存的内容。 | — |
| `Read`：管道和设备 | 管道作为流读取，中断可以结束读取；会阻塞或永不结束的设备文件（`/dev/stdin`、`/dev/tty`、`/dev/zero`、`/dev/random` 等）会被拒绝，其他特殊文件（如 `/dev/null`）则会读取 | 所有不是普通文件或目录的文件都会被拒绝，包括管道和 `/dev/null` | 完成于 2026-11-21。**保持现有覆盖。** | **部分目标。** 在配置的文件系统策略内匹配受支持的特殊文件错误。 |
| `Glob`、`Grep`：提供方式 | 较新版本在 macOS 和 Linux 上不提供它们，模型会通过 `Bash` 使用 `find` 和 `grep` | 始终随 `Bash` 提供 | 完成于 2026-11-18（`092e61dcc8`）。**保持现有覆盖。** Claude Code 自带的 `find` 和 `grep` 会在 `Bash` 中代替它们，因此 Claude Code 在那里不提供这两个工具；Codex 没有这种替代。 | — |
| `WebFetch`：时间限制 | 每次请求 60 秒；从 2.1.268 起，整个获取过程限时 5 分钟（`CLAUDE_CODE_WEBFETCH_DEADLINE_MS`） | 每次请求 60 秒，整个获取过程 5 分钟（`CLAUDE_CODE_WEBFETCH_DEADLINE_MS`），超过后调用失败，错误文案是本 fork 自己的 | 完成于 2026-11-18（`5e56c5502a`）；截止时间完成于 2026-12-01。 | — |
| `Agent`：结果 | 代理的回答，随后是它的 id（`agentId: ... (use SendMessage ...)`）和一个 `<usage>` 块；钩子的 `tool_response` 还包含 `totalToolUseCount`、`totalDurationMs`、`totalTokens` 和 `usage`，以及后台代理的 `outputFile` | 代理的回答；`tool_response` 包含 `status`、`agentId`、`content` 和 `prompt` | 完成于 2026-11-18（`bf914e9b33`）。**留给 jjcn。** 计数和用量需要由 Codex 的代理 API 上报。 | **完整目标。** 在整个生命周期中输出 Claude 的代理结果和状态转换。 |
| `Bash`：钩子的 `tool_response` | `stdout`、`stderr`、`interrupted` 以及更多字段（`isImage`、`returnCodeInterpretation`、`backgroundTaskId`、`persistedOutputPath` 等） | `stdout`、`stderr`、`interrupted` 以及其中部分字段 | 完成于 2026-11-17（`c14ae9210a`）。**留给 jjcn。** 其他字段需要由 Codex 的执行器上报。 | **部分目标。** 从 jjcn 的任务注册表输出其余后台和中断字段。 |
| `NotebookEdit`、`ListMcpResourcesTool`、`ReadMcpResourceTool` | 提供（较新版本通过工具搜索找到） | 直接提供：`NotebookEdit` 与 Claude Code 中的版本相同（采用其校验、单元格 ID、Notebook 以一个空格缩进写入、先读取且之后未被修改、当轮次有多个环境时支持 `environment_id`），运行在补丁运行时之上，并由 Guardian 按它将要应用的补丁进行审查；资源工具则基于 Codex 自己的工具，直接提供，或者对 Codex 将资源工具置于其工具搜索之后的模型，通过该搜索找到；资源的二进制内容会完整保存到文件，不受输出预算限制，而模型读取的文本则会按该预算截断；不提供资源工具中来自 Codex 的 `cursor` 和 `environment_id`。未知服务器的错误沿用 Codex 的 | 完成于 2026-12-01；环境和 Guardian 对 `NotebookEdit` 的审查完成于 2026-12-07 | — |
| `Read`：`allow_large` | 较新版本（2.1.296）：当上下文还有空间时，模型可以在一次调用中读取超出通常限制的文本文件 | 已采用：可超出通常限制，上限为模型上下文窗口的十分之九减去对话已用部分 | 完成于 2026-12-01 | — |
| 会话上限：`CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS`、`CLAUDE_CODE_MAX_SUBAGENTS_PER_SESSION`、`CLAUDE_CODE_MAX_WEB_SEARCHES_PER_SESSION` | 较新版本：最多同时运行 20 个子代理（2.1.217；纯数字形式的正数可以改变该上限），超过上限的启动会失败，并给出 `Concurrent subagent limit reached`；每个会话的总数没有上限（2.1.224）；超过 200 次搜索（或所设置的数量）后，`WebSearch` 会返回一条通知，让模型基于已找到的内容继续 | 并发上限若设置，而 `config.toml` 未设置该项，则采用 Codex 的 `[agents] max_concurrent_threads_per_session`，并沿用 Codex 的拒绝提示；该上限未设置时，采用 Codex 自己的上限（6）。总数不设上限。`WebSearch` 按每个 Codex 线程分别统计搜索次数（子代理单独统计），超过上限后返回一条通知，其措辞由本 fork 自己确定，文档并未给出 | 完成于 2026-12-01 | — |

#### 权限规则

启用 Claude 工具集后，每次 Claude 工具调用执行前，都会依据 `~/.claude/settings.json`、`.claude/settings.json` 和 `.claude/settings.local.json` 中的 `permissions.allow`、`ask` 和 `deny` 规则接受检查。规则的匹配方式与 Claude Code 相同（参见“完全兼容”）。规则匹配之后如何处理由 Codex 决定，因为决定会交给 Codex 自身的审批路径：

| 规则 | 结果 | ccn 状态 | jjcn |
| --- | --- | --- | --- |
| `deny` | 工具不会运行；模型会收到 Claude Code 的拒绝信息（`Permission to use Bash with command ... has been denied.`、`Permission to read ... has been denied.` 等）。 | 完成于 2026-11-18（`6c5d824b9f`）、`4e25eb7045`。**保持现有覆盖。** | — |
| `allow` | 对于 Codex 原本会询问的 `Bash`、`Write` 或 `Edit` 调用，无需询问即可运行。它仍在沙箱中运行，因为该规则决定的是 Codex 编排器针对 `exec_command` 和 `apply_patch` 作出的审批，而不是沙箱本身；它不覆盖离开沙箱的请求（`dangerouslyDisableSandbox`）、Codex 禁止的命令，或需要人工介入的托管规则。MCP 调用会跳过 Codex 的 MCP 审批。Codex 从不询问的工具（`Read` 等）照常运行。 | 完成于 2026-11-18（`6c5d824b9f`）、`4e25eb7045`。**保持现有覆盖。** | **部分目标。** 转换兼容的审批，同时明确保留沙箱的约束力。 |
| `ask` | 即使是 Codex 原本不会询问的 `Bash`、`Write` 或 `Edit` 调用，也会发起询问，并以该规则为由，且不会记住“本次会话内批准”供后续调用使用。对于 Codex 没有对应审批流程的工具（`Read`、`Glob`、`Grep`、`WebFetch`、MCP 工具等），会使用 Codex 的审批提示进行询问，显示工具及其输入；拒绝后，模型会收到 Claude Code 的拒绝结果。当审批策略无法询问时（`never`，或未启用规则审批的 `granular`），调用会被拒绝，这与 Claude Code 在非交互会话中的拒绝行为一致。 | 完成于 2026-11-18（`6c5d824b9f`）、`4e25eb7045`。**保持现有覆盖。** | **部分目标。** 通过 jjcn 的审批接口提供受支持的工具级询问行为。 |
| 无 | 与 Codex 自己的工具一样，由 Codex 决定。 | 完成于 2026-11-18（`6c5d824b9f`）。**保持现有覆盖。** | — |

规则虽然按 Claude Code 的方式读取，但实际判定仍会不同：

| 行为 | Claude Code | Codex | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| 包含超过 50 个部分的命令 | 会询问 | 与其他命令一样逐部分匹配 | 完成于 2026-11-18（`6c5d824b9f`）。**保持现有覆盖。** | — |
| 包含多个 `cd` 的命令，或同时包含 `cd` 和 `git` 的命令 | 即使有精确的允许规则，也始终会询问 | 没有允许规则能覆盖它，因此由 Codex 决定 | 完成于 2026-11-18（`6c5d824b9f`）。**保持现有覆盖。** 这类命令由 Codex 自身的审批决定，在策略要求时进行询问。 | — |
| 针对带有命令替换、子 shell、命令组或控制流的命令的允许规则 | 内部的命令也会参与匹配，只有内部每条命令都匹配时，整个命令才会被允许；`"$(cat <<'EOF' ... EOF)"` 就是它所承载的文本 | 任何前缀或通配符允许规则都不会覆盖这样的命令；除非有精确规则明确指定，否则由 Codex 决定；定界符加了引号时，`"$(cat <<'EOF' ... EOF)"` 就是它所承载的文本，所以 `Bash(git commit:*)` 能覆盖这样写出的提交信息 | 完成于 2026-11-21。**保持现有覆盖。** | **部分目标。** 在 jjcn 的策略下解析并检查受支持的复合 shell 命令。 |
| 无人可询问时的 `ask`：模型收到的文本 | 取决于模式（`dontAsk`、后台代理、`claude -p`） | `Permission to use <tool> has been denied`，并以该规则为由 | 完成于 2026-11-18（`4e25eb7045`）。**保持现有覆盖。** Claude Code 的文本取决于 Codex 不具备的模式；这里给出的是 Claude Code 在拒绝时使用的文本。 | — |
| `permissions.denyInsteadOfPrompting`、`--permission-prompts none` | 拒绝原本会等待用户的工具调用。用户设置或托管设置可以启用它 | 用户设置会拒绝由 Claude 适配器直接处理的显式 `ask` 规则，例如 Read 或 Skill。委托给 Codex 的审批仍沿用现有策略 | 完成于 2026-11-22。**P0 部分完成。** | **部分目标。** 在共享审批流程的权限请求钩子之后应用此设置，并支持该 CLI 选项。 |
| 任何允许规则都覆盖不到的文件 | 无论允许规则如何规定，`.git`、`.vscode`、`.idea`、`.claude`（`.claude/worktrees` 除外）、shell 配置文件、`.gitconfig`、`.gitmodules`、`.ripgreprc`、`.mcp.json` 和 `.claude.json` 都会被询问，针对整个 `Edit` 工具的规则也不例外；较新版本（2.1.330）还加入了 `.config/git` 下的 Git 配置，以及 `.husky`、`.cargo` 和 `.devcontainer` 下的文件等 | 这些文件同样被排除在所有允许规则之外；当 `CLAUDE_CONFIG_DIR` 为用户的 Claude 目录指定另一个名字时，该目录（其 `worktrees` 除外）也被排除。Claude 匹配器只是不给出预批准，编辑是否需要提示仍由 Codex 决定（参见“不打算做”） | 完成于 2026-11-20（`2a011b3a43`）；2026-11-22 加入 2.1.330 中的名称；2026-11-23 纳入重命名的 Claude 目录。**P0 部分完成。** 受保护路径匹配。 | **部分目标。** 在共享审批流程中强制触发受保护路径提示。 |
| 允许规则下的 exec 包装器和 `find` 操作 | 自 2.1.113 起，前缀规则和通配符规则不能预先批准 exec 包装器或 `find -exec`、`-delete`、`-fprint` 等操作；精确规则则可以 | Bash 适配器会应用这一限制，并将剩余的任何审批交给 Codex。如果 `find` 中包含 shell 会展开的成分（参数替换或命令替换、花括号展开、未加引号的 glob、`$'...'`），也同样视为受限制，因为展开后可能产生操作。关闭 Claude 工具时，如果某条允许规则的前缀指定了这些包装器之一或 `find`，或以任意包装器结尾（`nice *`、`timeout 30 *`、`xargs *`），exec 策略导入器会跳过该规则，因为原生前缀无法检查完整调用 | 完成于 2026-11-22。**P0 部分完成。** | **部分目标。** 将这些设置应用于原生 shell 工具时，保持精确命令匹配与前缀匹配的区分。 |
| `Tool(param:value)` 与工具名通配符 | 拒绝规则和询问规则可以在规范化之前匹配标量参数，也可以用通配符匹配工具名。MCP 参数规则来自 CLI，允许规则则使用特定于工具的语法 | 启用 Claude 工具集后，拒绝规则和询问规则会匹配内置工具的显式标量 JSON 字段，以及工具名中的 `*`。路径、命令和 URL 选择器保留各自的语法。以 `:*` 结尾的 `Bash` 或 `PowerShell` 规则同时既是前缀规则又是参数规则，与 Claude Code 2.1.331 相同（在其中试过；其文档并未说明）。例如，`Bash(run_in_background:*)` 既匹配设置了该字段的调用，也匹配以该词开头的命令。唯一的例外是 `Bash(timeout:*)`，它只针对程序 `timeout`，而 Claude Code 还会匹配所有设置了时间限制的调用；`Bash(timeout:5000)` 在两者中都是参数规则。裸工具名通配符还会从注册表中移除被拒绝的工具 | 完成于 2026-11-22。**P0 部分完成。** | **部分目标。** 应用来自 CLI 的 MCP 参数规则，在存在 Skill 别名时进行匹配，并在服务器身份可用后支持限定作用域的 MCP 允许 glob。 |
| 关于规则的警告 | Claude Code 会在启动时报告格式错误的规则、用错工具的选择器，以及某些宽泛的 Bash 允许规则 | ccn 会报告格式错误的括号、不受支持的主输入选择器、本应写在 Read 或 Edit 上的路径规则，以及跨子命令的简单 Bash 通配符模式。诊断信息会给出设置文件和确切的数组条目 | 完成于 2026-11-22。**P0 部分完成。** 用户设置和受信任的项目设置。 | **部分目标。** 校验托管规则和 CLI 规则，并覆盖未知工具名等额外诊断。 |
| 项目文件路径规则中的 `/path` | 相对于会话的第一个工作目录 | 相对于其 `.claude` 中存有该文件的目录，也就是工作目录 | 完成于 2026-11-18（`6c5d824b9f`）。**保持现有覆盖。** 在本 fork 的会话中，这两个目录是同一个目录，因为本 fork 从工作目录读取项目文件。 | — |
| Codex 不信任的项目中的 `allow` 规则（`config.toml` 中没有为该项目设置 `trust_level = "trusted"`） | 该文件夹受信任后才会应用 | 不应用，因为这些文件随仓库而来；其 `deny` 和 `ask` 规则仍会保留 | 完成于 2026-11-20（`2a011b3a43`）。**保持现有覆盖。** | — |
| `Read` 和 `Edit` 规则，以及 shell 命令 | 拒绝规则还会检查 Claude Code 能理解的命令（`cat`、`sed`、`rm` 等）的路径，以及输出重定向的路径 | 它们只作用于文件工具，命令则需要 `Bash(...)` 规则 | 完成于 2026-11-18（`6c5d824b9f`）。**保持现有覆盖。** | **部分目标。** 在原生文件工具和可识别的 shell 操作中应用兼容的路径策略。 |
| 服务器名称包含 `__` 或以 `_` 结尾时的 `mcp__<server>` 和 `mcp__<server>__*` | 较新版本（2.1.299）只匹配指定名称的服务器。`mcp__a` 不会覆盖名为 `a__b` 或 `a_` 的服务器，并且代理的 `tools` 也只接受指定服务器的工具 | 对于名称中包含 `__` 的服务器也是如此；每个工具所属的服务器可从 Codex 的 MCP 注册表中得知（尚未见过的工具会在其第一个 `__` 处拆分）。名称以 `_` 结尾的服务器仍会被去掉末尾下划线后的名称对应的规则覆盖，因为 Codex 的工具名会丢弃这个 `_` | 完成于 2026-11-18（`6c5d824b9f`）。完成于 2026-12-01对名称包含 `__` 的服务器的支持。**保持现有覆盖。** 区分 `a_` 和 `a` 需要 Codex 在工具名中保留这个 `_`。 | — |
| `Read`、`Write`、`Edit`、`Glob` 和 `Grep` 路径中的符号链接 | 会检查给出的路径以及通往文件的路径上的每一个链接。只要其中任意一个命中拒绝或询问规则，就按该规则决定；允许规则则必须覆盖所有这些路径和链接。较新版本（2.1.268）还会把通过符号链接目录编写的拒绝或询问规则（macOS 上的 `Read(//etc/**)`）应用于按真实位置给出的路径 | 会以同样的方式检查给出的路径、沿链接逐一到达的每个位置，以及链接最终指向的路径（如果文件尚不存在，则解析其最近的现有目录），因此其中任何一项命中拒绝规则都会拒绝该链接，允许规则则必须覆盖所有这些位置和路径。逐个读取链接只在运行 Codex 的机器上进行；其他机器上的执行器只提供给出的路径及其最终路径。通过符号链接目录编写的拒绝或询问规则也会匹配按真实位置给出的路径；会话首次读取规则时，该目录会在运行 Codex 的机器上解析，因此之后创建的链接不会被识别 | 完成于 2026-11-21；逐个链接以及通过链接目录的规则完成于 2026-11-21。** 保持现有覆盖。** | — |
| `WebFetch`：非文本内容 | 与其他内容一样，为次级模型按 UTF-8 解码，同时还会保存到结果中指定的文件，并在结果后附上 `[Binary content (<type>, <size>) also saved to <path>]` | 在本地执行器上行为相同，文件位于系统的临时目录（`ccn-webfetch/`）中；在远程执行器上，或者正文无法通过文件传递时，不会保存任何文件 | 完成于 2026-12-01 | — |

Claude Code 还有与规则相关、但 Codex 未应用的内容（`defaultMode`、`additionalDirectories`、Claude Code 自身的检查、托管文件），这些内容列在“留给 jjcn”和“不打算做”下。

#### 添加工具

这一层位于 `codex-rs/core/src/tools/claude/`，每个工具一个文件；不依赖 Codex 类型的内容（描述、参数文本、结果格式化、编辑操作本身）位于 `codex-rs/claude-compat/src/tools/`，同样每个工具一个文件，测试文件也放在旁边。新增工具时：

1. 添加 `<tool>.rs`，其中提供 `install(swap: &mut ToolSwap)`；该函数通过 `swap.take("<codex tool>")` 取出它委托给的 Codex 运行时（这会从模型可见的内容中移除该工具），并添加一个以 Claude Code 工具名命名的处理程序。
2. 在 `mod.rs` 的 `replace_codex_tools` 中添加一行 `<tool>::install(&mut swap)`，并把它的名字加入 `OFFERED_TOOLS`，以便其他描述可以指向它。
3. 用 `delegated(&invocation, payload)` 构造 Codex 调用，它会保留模型调用的会话、轮次、取消状态和 diff 跟踪器，并返回包含 Claude Code 的文本和 `tool_response` 的 `ClaudeToolOutput`。
4. 委托前用一行代码检查权限规则，并持有该守卫直到委托调用完成：`let _permission = check_permission(&invocation, <TOOL>, PermissionInput::<input>).await?;`，其中输入为 `Tool`（只有名称：`TodoWrite`、`WebSearch`、`AskUserQuestion`）、`ReadPath(&path)`（`Glob`、`Grep`：所搜索的绝对目录）、`EditPath(&path)`、`Command(&command)`、`Url(&url)`（`WebFetch`）或 `Content(&text)`（`Agent`：子代理类型）。

钩子名称无需再做额外处理，因为函数工具会自行报告名称。只有 `Bash` 由 `add_shell_tools` 注册，shell 选项也由它管理。

### 设置

| 行为 | Claude Code | Codex | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| `env` | 写入 Claude Code 自身的环境（用户文件中的变量在启动时写入，项目文件中的变量在文件夹受信任后写入），因此 Claude Code 本身以及由它启动的所有进程都能看到这些变量：命令、钩子、MCP 服务器 | 写入 Codex 运行的命令的环境，而不是 Codex 自身的环境；只有 Codex 信任项目（`trust_level = "trusted"`）时才加入项目文件；`config.toml` 中的 `shell_environment_policy.set` 优先于它 | 完成于 2026-11-20（`2a011b3a43`）。**留给 jjcn。** Codex 自身的环境在读取设置之前就已设定；随 Codex 启动的钩子和 MCP 服务器需要调整启动顺序。 | **部分目标。** 通过 jjcn 的原生设置加载器，应用文档中说明的环境作用范围。 |
| `permissions`，关闭 Claude 工具集 | 应用于 Claude Code 的工具 | 仅针对命令作近似处理：指定命令前缀的 Bash 规则（`Bash(git status)`、`Bash(git diff*)`、`Bash(gh pr *)`、`Bash(npm run:*)`）会逐词转换为同前缀的 Codex 命令规则。`allow` 无需询问即可运行（在沙箱中运行，除非命令要求离开沙箱；与 Codex 的允许规则不同，它本身不会解除沙箱限制），`ask` 会询问，`deny` 则禁止；与 Claude Code 一样，最严格的匹配规则生效。末尾被 `*` 截断的词（`--force*`）只匹配该词本身。只读取用户文件。其他工具的规则、命令中的通配符、`defaultMode` 和 `additionalDirectories` 均不应用 | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** | **部分目标。** 通过 jjcn 的权限机制，把兼容的 Claude 规则应用到等价的原生工具上。 |
| `permissions`，开启 Claude 工具集 | 应用 | 来自三个文件的全部 `allow`、`ask` 和 `deny`；见“权限规则”。此时不会加载上面的近似规则 | 完成于 2026-11-18（`6c5d824b9f`）。**保持现有覆盖。** | — |
| 会话期间设置文件的变更 | 这些文件会受到监视；编辑会作用于正在运行的会话，会话期间创建的文件会被加载（项目的 `.claude` 中也是如此，文件夹在会话期间创建时也不例外），并运行 `ConfigChange` 钩子 | 一旦某个设置文件（或 `~/.claude.json`）被写入、创建或删除，Codex 就会重新读取：在每条提示词和每次工具调用之前，它会比较每个文件的长度和修改时间与上次读取时是否一致。随后应用钩子、Claude 工具集开启时的权限规则、`env`（用于此后运行的命令）、Claude Code 各 MCP 服务器的获批状态、自动记忆目录（像启动时一样设为可写），以及工具集关闭时的 Bash 规则；`effortLevel` 和 `model` 则与 Claude Code 一样，在下一个会话生效。`ConfigChange` 最先运行，针对 `user_settings`、`project_settings` 和 `local_settings`，使用的是编辑前的钩子；如果某个钩子阻止，该编辑会在文件再次变化之前无法生效，同一时刻更改的另一个文件也会被一并搁置。一次阻止会对该进程的所有会话生效（包括后台服务器的会话），而技能文件的变更不会运行 `ConfigChange`。变更在下一条提示词或下一次工具调用时生效，不会在一次调用运行期间生效；已启用的插件见“留给 jjcn” | 完成于 2026-11-21；`env`、MCP 审批、自动记忆、Bash 规则和 `ConfigChange` 于 2026-12-01 完成。 | **部分目标。** 使用负责这些设置的注册表重新加载对生命周期敏感的设置。 |
| `effortLevel` | 默认的推理强度级别，来自设置该级别的最高优先级设置文件；在 `modelSettings` 中为该模型保存的级别优先，`--effort` 和 `CLAUDE_CODE_EFFORT_LEVEL` 会覆盖它，较新版本只将用户文件中的 `effortLevel` 应用于 Opus 5、Fable 5.1 及更早的模型 | 当 Codex 自身的配置（`config.toml`、profile、`-c`）没有设置 `model_reasoning_effort` 时，将其作为该设置的默认值，对所有模型生效：`low`、`medium`、`high` 和 `xhigh` 分别对应 Codex 的同名级别，`max` 按 `xhigh` 处理，其他值则忽略；后读取的文件优先，项目文件只有在 Codex 信任项目时才生效。不读取 `modelSettings` 和 `CLAUDE_CODE_EFFORT_LEVEL`。每个会话读取一次 | 完成于 2026-11-21。**保持现有覆盖。** | **部分目标。** 针对受支持的模型映射推理强度别名和覆盖值。 |
| `language` | 回复、生成的标题和语音听写的默认语言 | 从用户设置和受信任的项目设置中读取回复语言。显式的 Codex 开发者提示词优先 | 完成于 2026-11-22。**P1 部分完成。** 回复语言。 | **部分目标。** 在生成的标题和听写功能可用时，使用同一设置。 |
| `attribution`、`includeCoAuthoredBy`、`includeGitInstructions` | 决定署名行，以及提示词中的 Git 说明；较新版本（2.1.281）接受 `"attribution": false`；默认情况下，提交末尾会有一行针对 Claude 模型的 `Co-Authored-By`，拉取请求末尾则会有一行写明 Claude Code；`CLAUDE_CODE_DISABLE_GIT_INSTRUCTIONS` 会覆盖 `includeGitInstructions` | `Bash` 描述遵循 `includeGitInstructions` 和该变量，并要求在提交和拉取请求的末尾分别写上 `attribution.commit` 和 `attribution.pr`；如果没有 `attribution`，则不作任何要求，因为 Claude Code 的默认值会写明 Claude Code 及其模型，而这在这里并不成立，所以 `includeCoAuthoredBy` 不会带来任何变化 | 完成于 2026-12-01 | — |

### 子代理

| 行为 | Claude Code | Codex | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| 子代理是什么 | 一种独立的代理类型 | 一个同名代理角色：其 `description` 是该角色的描述，其正文是该角色的开发者指令，其 `effort` 是推理强度（`low`、`medium`、`high`、`xhigh`，`max` 按 `xhigh` 处理；数字则省略）。开启 Claude 工具集时，其 `model` 是 `ccn-config.toml` 的 `[hooks.models]` 所映射到的 Codex 模型，排在 `Agent` 调用自身的 `model` 之后；表中未映射的模型会被省略（见“不打算做”） | 完成于 2026-11-20（`f987126bd2`）；`model` 于 2026-11-21 完成。**保持现有覆盖。** | **部分目标。** 基于受支持的提供商，为 Claude 子代理提供独立的角色和生命周期语义。 |
| 子代理与同名的 Codex 角色 | 不适用 | Codex 自己的角色优先 | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** | **完整目标。** 在 jjcn 注册表中应用兼容 Claude 的角色优先级。 |
| `tools` 和 `disallowedTools` | 应用 | 仅在开启 Claude 工具集时应用；关闭时忽略。开启时，名称采用模型所看到的那些名称，分别是 Claude Code 使用的名称、MCP 工具的 `mcp__<server>__<tool>`，以及没有对应 Claude 工具的 Codex 工具所用的 Codex 自己的名称；服务于某个 Claude 工具的 Codex 工具会随它一起被过滤（`write_stdin` 随 `Bash`，Codex 的其他代理工具随 `Agent`）。托管工具（Codex 内置的网页搜索）以及代码模式和工具搜索添加的工具不会被过滤 | 完成于 2026-11-18（`bf914e9b33`）。**留给 jjcn。** 托管工具以及代码模式和工具搜索添加的工具都在工具注册表之外选择。 | **部分目标。** 在可控范围内，对受支持的原生、托管和代理工具应用过滤。 |
| 子代理自行启动代理 | 较新版本允许，深度为 3 层（`CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH`）；参考源码不允许 | 在 Codex 的深度限制内允许 | 完成于 2026-11-18（`bf914e9b33`）。**保持现有覆盖。** | **部分目标。** 在文档所述的会话限制内，匹配受支持的嵌套和团队路由。 |
| `tools` 未提供任何工具的子代理 | 较新版本（2.1.208）会拒绝启动它。`Agent` 调用会失败，并给出消息，逐项说明这些条目无法识别、对子代理不可用，或在本会话中没有匹配到任何工具；`tools` 缺失，或在去掉 `disallowedTools` 后为空，则不会被拒绝 | 相同的拒绝行为和提示文本，根据调用 `Agent` 的代理所拥有的工具来判断；如果条目指向某个 MCP 服务器或 Claude Code 的某个工具，则视为在本会话中没有匹配到任何工具，否则视为无法识别 | 完成于 2026-11-21。**保持现有覆盖。** 判断所用的工具是调用代理拥有的工具，也就是被启动的代理能够获得的工具。 | — |
| 同名子代理中哪一个胜出 | 插件提供的，然后是用户的，然后是项目的，然后是通过 `--agents` 给出的，最后是托管的，顺位靠后的胜出 | Codex 自己的角色，然后是项目的，然后是用户的，然后是插件的，顺位靠前的胜出 | 完成于 2026-11-19（`4ff3147125`）。**保持现有覆盖。** | **完整目标。** 当两种插件类型都提供代理时，应用文档中说明的来源优先级。 |
| `maxTurns` | 子代理在达到该轮数（模型请求次数）后停止；较新版本（2.1.246）会把输出标记为部分结果，并且之后可以恢复它 | 代理的一轮在达到该模型请求次数后结束，其最后一个回答作为结果保留，不带部分标记；之后发给它的消息（`send_input`）会开启新的一轮并重新计数。不是正整数的值会被省略 | 完成于 2026-11-21。**保持现有覆盖。** | **完整目标。** 匹配代理的轮次计数，并处理续接过程中的句柄生命周期。 |
| `skills` | 对于前 32 个不重复的名称，它列出的每个技能的全文会在启动时放入子代理的上下文，位于提示词之后；模型不可调用（`disable-model-invocation`）或未找到的技能会被跳过，并在调试日志中记录一行 | 开启 Claude 工具集时，同样的技能会按 `Skill` 工具展开后的形式，紧跟 `Agent` 调用提示词之后出现在代理的第一条消息中，先按名称查找，再查找代理所属插件中的同名技能，最后查找任意插件中的技能；其中的 `${CLAUDE_SESSION_ID}` 取调用会话的值。关闭工具集时忽略 | 完成于 2026-11-21。**保持现有覆盖。** 查找方式、顺序和 32 个的上限沿用 Claude Code；未开启 Claude 工具集时的预加载是 jjcn 的做法。 | — |
| `mcpServers` | 内联服务器会在子代理启动时连接，仅供该子代理使用，并在子代理结束时断开；只写名称则指向已配置的服务器，子代理共享它的连接。项目中的代理文件只有在文件夹受信任后（2.1.238）才会带上其内联服务器；插件中的代理不能有内联服务器 | 内联服务器会被加入代理自己的配置，与父代理的服务器放在一起，因此只有该代理会启动它们；内联服务器的名称若与代理已有的服务器相同，该内联服务器会被省略，而仅写名称不会带来任何变化，因为代理本来就有父代理的服务器。项目中的代理文件只有在 Codex 信任项目（`trust_level = "trusted"`）时才会带上它们，用户目录（`~/.claude/agents`）中的代理文件则始终会带上；插件中的代理所带的内联服务器会被忽略。`${VAR}` 按 `.mcp.json` 中的方式展开；Codex 无法读取的服务器（`sse` 或 `ws` 类型）会被跳过，并在日志中记录一行 | 完成于 2026-11-21。**保持现有覆盖。** 只写名称的服务器，就是代理已经从父代理那里获得的那一个。 | **完整目标。** 匹配具名 MCP 服务器和内联 MCP 服务器的隔离与作用范围。 |
| `Agent`：内置类型 `Explore` 和 `Plan` | 与 `general-purpose` 一同提供；两者都是只读的（移除 `Agent`、`ExitPlanMode`、`Edit`、`Write` 和 `NotebookEdit`），并且启动时不带 `CLAUDE.md` 文件 | 会提供，并带上 Claude Code 的描述、提示词和工具列表，优先级低于所有同名代理。它们会以子代理文件的形式写入 `$CODEX_HOME/ccn/claude-agents`，并像用户代理文件那样加载。`Explore` 请求使用 `opus`，它将运行在 `[hooks.models]` 映射到的模型上，否则使用父代理的模型；`Plan` 使用父代理的模型。它们会获得 `CLAUDE.md` 文件（不应用 `omitClaudeMd`，见“留给 jjcn”）。其他内置类型（`statusline-setup`、`claude-code-guide`、`web-fetch`）不提供 | 完成于 2026-12-01 | — |
| `autoCompactWindow`（较新版本，2.1.296） | 子代理对话被压缩时的上下文大小，单位为 token（100,000 或以上）；按 `parseInt` 的方式读取，因此 `200k` 会被读成 200 并被忽略 | 以同样的方式读取，并作为 Codex 在窗口十分之九处的自动压缩上限交给代理，因为 Codex 在模型窗口的十分之九处压缩；它只会调低代理原本会有的上限 | 完成于 2026-12-01 | — |
| `CLAUDE_CODE_SUBAGENT_EFFORT` | 较新版本（2.1.316）：未指定推理强度的子代理所使用的推理强度；不适用于 fork、fork 出的技能或团队成员 | 该推理强度用于未指定推理强度的 `Agent` 调用，适用于默认类型和文件中未指定推理强度的 Claude Code 子代理；取值来自设置文件的 `env` 和环境变量，Codex 角色保留自己的推理强度。也应用于未指定推理强度的 `context: fork` 技能 | 完成于 2026-12-01 | — |

### MCP 服务器

| 行为 | Claude Code | Codex | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| Codex 自行配置的同名服务器 | 不适用 | 由 Codex 自己的配置处理 | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** | **完整目标。** 在 jjcn 设置层中对其来源应用与 Claude 兼容的优先级规则。 |
| 记录在 `~/.claude.json` 项目条目中的项目服务器审批 | 这是旧位置，后来已迁移到设置文件 | 仍然有效 | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** 这条记录位于用户自己的文件中，而 Claude Code 已将这类记录迁入设置文件；同时读取旧位置，就能保留迁移前做出的审批。 | — |
| 在无人参与的会话中，无人审批过的项目服务器 | 只要未禁用就会启动 | 从不启动 | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** | **部分目标。** 在受支持的无头模式中，使用已存储或明确授权的审批。 |
| MCP 工具名称 | `mcp__<server>__<tool>`，服务器名称中除字母、数字、`_` 和 `-` 之外的任何字符都替换为 `_` | Codex 自己的 MCP 工具命名，权限规则和钩子匹配器看到的就是这种名称 | 完成于 2026-11-17（`80c1279420`）。**保持现有覆盖。** | **完整目标。** 在 jjcn 的整个 MCP 注册表中应用 Claude 的工具标识。 |
| 项目自身的设置文件批准其 `.mcp.json` 服务器（`.claude/settings.json` 或 `.claude/settings.local.json` 中的 `enabledMcpjsonServers`、`enableAllProjectMcpServers`） | 文件夹受信任后才会计入；较新版本在不受信任的文件夹中会忽略这些设置 | 仅在 Codex 信任的项目中计入。在其他情况下，只有用户自己的文件可以批准服务器；无论哪种情况，项目文件中的禁用设置都会被遵守 | 完成于 2026-11-20（`2a011b3a43`）。**保持现有覆盖。** | — |
| 远程服务器 `url` 和 `headers` 中的凭据变量 | 按空值读取，包括 `:-default` 默认值在内，这样声明就无法将它们发送出去；文档只给出示例，并非完整列表 | Claude Code 给出的示例（`ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN`、`AWS_BEARER_TOKEN_BEDROCK`、`HTTPS_PROXY`、`NPM_TOKEN` 等）以及 Codex 自己的示例（`OPENAI_API_KEY`、`CODEX_API_KEY`）都按空值读取；其他凭据则会展开 | 完成于 2026-11-20（`f987126bd2`）。**保持现有覆盖。** | **部分目标。** 通过显式的 MCP 凭据映射使用已授权的提供商凭据。 |
| 服务器未设置 `timeout` 时 MCP 工具调用的时间限制 | `MCP_TOOL_TIMEOUT`，否则约为 28 小时；一次调用若连续 5 分钟没有发送任何内容（stdio 服务器为 30 分钟，`CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT`），就会提前结束 | `MCP_TOOL_TIMEOUT`（见“完全兼容”），否则采用 Codex 默认的 5 分钟 | 完成于 2026-11-21。**保持现有覆盖。** Codex 对调用没有空闲时限，因此 Claude Code 的 28 小时会让挂起的调用等上那么久。 | — |
| 远程服务器的 `headersHelper` | 一个 shell 命令，每次连接时运行，并在收到 `401` 或 `403` 后再次运行；该命令须在 10 秒内完成，返回的 JSON 请求头对象会覆盖静态 `headers` 发送；它可以读取 `CLAUDE_CODE_MCP_SERVER_NAME`、`CLAUDE_CODE_MCP_SERVER_URL`，如果服务器属于插件，还能读取 `CLAUDE_PLUGIN_ROOT`；它会根据服务器的声明位置，从插件根目录、项目目录或 `~/.claude` 运行；项目或插件的 helper 运行时不会获得凭据变量，较新版本（2.1.238）只有在文件夹受信任后，才会运行 `.mcp.json` 中的 helper 或 `~/.claude.json` 项目条目中的 helper；helper 失败时仍保留静态 `headers`；插件 helper 中的 `${user_config.*}` 会让服务器处于配置错误状态（2.1.207） | 它会成为 Codex 的 `http_headers_helper`，变量、时限和重新运行的方式都相同；其请求头会覆盖静态请求头，但 `Authorization` 除外，对于 `Authorization`，静态值（或 Codex 登录令牌）优先；插件的 helper 从插件根目录运行，而 `.mcp.json` 中的 helper 或 `~/.claude.json` 项目条目中的 helper，在 Codex 不信任的项目中会被丢弃。其他 helper 从 Codex 的工作目录运行，并且每个 helper 只能获得 Codex 为 MCP 服务器准备的最小环境（`HOME`、`PATH`、`USER`、`LANG`、`TMPDIR` 等），用户自己的服务器也不例外。helper 失败会导致连接失败。插件 helper 中的 `${user_config.*}` 会使该服务器被排除并报错。声明中 Codex 自己的 `http_headers_helper` 优先 | 完成于 2026-11-21。**保持现有覆盖。** | **部分目标。** 在 jjcn 的凭据策略内支持兼容的 helper 优先级。 |
| 服务器的 `oauth` 配置块 | `clientId`、`callbackPort`、`scopes`（一个以空格分隔的字符串，优先于自动发现的作用域）和 `authServerMetadataUrl`；客户端密钥保存在钥匙串中，并在添加服务器时设置 | `clientId` 和 `callbackPort` 会成为服务器的 `oauth.client_id` 和 `oauth.callback_port`，`scopes` 则成为服务器的 `scopes`；`authServerMetadataUrl` 会被丢弃，并在日志中给出警告（Codex 会自行发现元数据）。不会读取 Claude Code 保存的密钥和登录信息：请使用 `codex mcp login <server>` 登录 | 完成于 2026-11-21。**留给 jjcn。** 元数据 URL 和 Claude Code 保存的密钥需要由 Codex 的 OAuth 客户端接管。 | **部分目标。** 为受支持的服务器匹配兼容的 OAuth 发现和凭据存储。 |

### 自动记忆

| 行为 | Claude Code | Codex | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| 指令和索引的显示位置 | 指令放在其系统提示词中，索引与 `CLAUDE.md` 文件放在一起 | 两者放在一起，位于项目指令之后 | 完成于 2026-11-17（`34b9401100`）。**保持现有覆盖。** | **部分目标。** 为兼容的记忆来源对齐放置位置和预加载时机。 |
| 指令中的工具名称 | Claude Code 的工具名 | 开启 Claude 工具集时，使用 Claude Code 的工具名（记忆用 `Write` 写入，任务列表名为“tasks”）；关闭时使用 Codex 的工具名：文件用 `apply_patch` 写入，任务列表为 `update_plan`。无论哪种情况，`AGENTS.md` 都会与 `CLAUDE.md` 一并被列为内容不应再次保存的文件 | 完成于 2026-11-17（`34b9401100`）；Claude Code 的工具名于 2026-12-01 完成。 | — |
| 无需审批写入记忆 | 始终允许 | 当会话可以写入其工作区（`workspace-write`）时，该目录会被加入沙箱的可写根目录；只读会话仍保持只读，完全访问权限则不需要额外处理。不允许增加该额外根目录的要求会让沙箱维持原状。在会话期间更改权限（`/permissions`）会移除这个额外根目录 | 完成于 2026-11-17（`34b9401100`）。**保持现有覆盖。** | — |
| 路径超过 200 个字符的项目 | 目录名截断到 200 个字符，并附上一个哈希 | 使用 Claude Code 为其创建的目录；当这样的目录恰好只有一个时，通过截断后的名称找到它，因为哈希取决于 Claude Code 运行在 Bun 还是 Node 上；在 Claude Code 创建出记忆目录之前，不存在记忆目录 | 完成于 2026-11-17（`34b9401100`）；Claude Code 所创建目录的处理于 2026-12-01 完成。 | — |
| 在 Codex 不信任的项目中，项目设置文件指定了该目录（`.claude/settings.local.json` 的 `autoMemoryDirectory`，以及其 `env` 中的记忆变量） | 文件夹受信任后才会采用 | 不采用：该目录会变为可写，文件会随仓库一同提供。这些文件仍然可以关闭记忆功能 | 完成于 2026-11-20（`2a011b3a43`）。**保持现有覆盖。** | — |

如果希望无论权限模式如何都让记忆目录保持可写，请自行将其添加到 `config.toml`：

```toml
[sandbox_workspace_write]
writable_roots = ["<MEMORY_DIR>"]
```

### 插件

Codex 的插件加载器已经能读取 Claude Code 的插件格式（`.claude-plugin/plugin.json`、`skills/`、`.mcp.json`、`hooks/hooks.json`）；它不知道的是用户安装了哪些插件。插件列表取自 Claude Code 自己的记录，每个已安装且启用的插件都会按原安装路径，作为同一 id 的已启用插件交给 Codex 的插件加载器：不会复制任何内容，也不会写入 Codex 的 `config.toml`。Codex 配置中的 `[plugins]` 策略对这些插件的适用方式与对 Codex 自己的插件相同；设置 `CCN_CLAUDE_COMPAT=0` 或关闭 Codex 的 `plugins` 功能，都会把它们全部排除。

| 行为 | Claude Code | Codex | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| Codex 以相同 id 配置的插件，或从任意市场以相同名称安装的插件 | 不适用 | Codex 的插件优先，Claude Code 的插件会被排除 | 完成于 2026-11-18（`471d20cf39`）。**保持现有覆盖。** | **完整目标。** 同时支持两种插件格式，并应用文档规定的重复项优先级。 |
| 依赖 Claude Code 独有机制的插件 | 会使用 | 整个插件被禁用，并在启动时给出警告；见下文“使用哪些插件” | 完成于 2026-11-18（`471d20cf39`）。**留给 jjcn。** 要保留插件受支持的部分而排除其余部分，插件加载器必须支持按部分加载。 | **部分目标。** 通过 jjcn 的插件生命周期运行兼容的本地 LSP、设置及其他受支持组件。 |
| 插件的 LSP 服务器（`lspServers`、`.lsp.json`） | 会启动；它们在编辑后向模型提供诊断信息，并提供 `LSP` 工具 | 无论 Claude 工具集开启还是关闭，都会为 `LSP` 工具和编辑后的诊断而运行（见“Claude 工具集”）。会为服务器设置 `CLAUDE_PLUGIN_ROOT`、`CLAUDE_PLUGIN_DATA` 和 `CLAUDE_PROJECT_DIR`，并在 `command`、`args`、`env` 和 `workspaceFolder` 中填充 `${CLAUDE_PLUGIN_ROOT}`、`${CLAUDE_PLUGIN_DATA}`、`${user_config.<key>}` 和 `${VAR}` | 完成于 2026-11-30。**保持现有覆盖。** | **完整目标。** 加载 LSP 清单，并为已启用的插件启动服务器。 |
| 哪些文件为 `userConfig` 提供普通值 | 合并所有设置文件中的 `pluginConfigs` | 仅使用 `~/.claude/settings.json` 中的 `pluginConfigs` | 完成于 2026-11-19（`4ff3147125`）。**保持现有覆盖。** 这些值会填入插件的命令和服务器，而读取插件变量时并不知道会话所在的项目，也不知道该项目是否受信任，因此在这一层无法区分仓库的设置文件与用户自己的设置文件。 | **完整目标。** 加载受支持的来源，并在 jjcn 的设置层中解析插件配置。 |
| 为 shell、监视器或 `headersHelper` 编写的钩子命令中的 `${user_config.<key>}` | 较新版本（2.1.207）会将其视为 shell 注入而拒绝：钩子通过 `args` 或 `$CLAUDE_PLUGIN_OPTION_<KEY>` 传递值 | 在为 shell 编写的插件钩子命令中，该写法会被拒绝：该钩子会被跳过，并在启动时给出警告，值则通过 `args` 或 `$CLAUDE_PLUGIN_OPTION_<KEY>` 传递；`headersHelper` 也会拒绝这种写法。监视器不会运行 | 完成于 2026-11-19（`4ff3147125`）。钩子命令于 2026-12-01 完成。 | **部分目标。** 在相同策略下，将替换扩展到监视器和 helper 的执行路径。 |
| 清单中以名称到条目的映射形式出现的 `commands` | 每个键都是命令名；对应条目以 `source` 文件或内联 `content` 提供正文，并用 `description`、`argumentHint`、`model` 和 `allowedTools` 覆盖文件中的 frontmatter | 读取带有 `source` 的条目，以条目的键命名，并用条目中的 `description`、`argumentHint`、`model` 和 `allowedTools` 覆盖文件中的 frontmatter；内联 `content` 不会被读取 | 完成于 2026-11-21；其余字段于 2026-12-01 完成。**留给 jjcn：** 内联 `content` 没有文件可供 Codex 的技能加载器读取，因为该加载器只读取文件。 | — |
| `plugin.json` 中的 `engines["claude-code"]` | 较新版本（2.1.323）：不在其指定版本范围内的插件不会被加载 | 对照这些表格所依据的 Claude Code 2.1.330，按 npm 的版本范围规则（不处理预发布版本）判断：超出范围的插件会像不兼容插件一样被禁用，并在启动时给出警告，而 `[claude.plugins] enable` 仍然会将其开启。无法读取的版本范围会让插件保持启用，并在日志中给出警告 | 完成于 2026-12-01 | — |

#### 使用哪些插件

所有已安装并启用的插件都会被使用，无论其中包含什么。只带命令、只带一个脚本或只带钩子的插件，与带有技能的插件一样会被使用。只有当插件依赖 Claude Code 有而 Codex 没有的机制，因而可能在 Codex 中表现异常或错误地改动内容时，才会被整体自动禁用。以下任一情况都属于这种情形：

- 它声明了 Codex 没有对应实现的组件：输出样式（`.claude-plugin/plugin.json` 中的 `outputStyles`，或清单未声明输出样式时使用的 `output-styles/` 目录）或通道（`channels`）；或
- 它的某个文件配置了 Claude Code 自身的界面。读取的文件包括 `commands/`、`agents/`、`skills/`、`hooks/` 和 `scripts/` 下的文件，以及清单为 `commands`、`agents`、`skills` 和 `hooks` 声明的路径下的文件，最多深入六层，每个文件不超过 1 MiB；README 文件、隐藏目录和 `node_modules` 不会被读取，插件中的其他内容（源代码、编译后的代码）也不会被读取。如果文件提到了 Claude Code 的某个设置文件（`settings.json` 或 `settings.local.json`），并且以完整单词的形式（两侧没有字母、数字或 `_`）提到了某个仅用于配置 Claude Code 界面的设置项，就视为该文件配置了界面。这些设置项是：`statusLine`、`statusLineEnabled`、`outputStyle`、`spinnerVerbs`、`spinnerTipsEnabled`、`spinnerTipsOverride`、`companyAnnouncements`、`prefersReducedMotion`、`syntaxHighlightingDisabled`、`terminalTitleFromRename`。

启动时会为每个被禁用的插件输出一条警告，说明它为什么被禁用以及如何启用。例如 claude-hud，其 `/claude-hud:setup` 命令会把 `statusLine` 合并进 Claude Code 的 `settings.json`：

```
Claude Code plugin claude-hud@claude-hud disabled: its commands/setup.md configures Claude Code's
`statusLine` setting, which Codex does not have. To use it anyway, add "claude-hud@claude-hud"
to `enable` under `[claude.plugins]` in $CODEX_HOME/ccn-config.toml
```

即使被判定为不兼容，只要列在 `$CODEX_HOME/ccn-config.toml` 的 `[claude.plugins]` 下 `enable` 中，插件仍会被使用；该检查是纯文本匹配，可能把一个只提到此类设置的插件误判为设置了该设置的插件。如果插件的安装路径已不存在，或者没有 Codex 加载器所需的可读 `.claude-plugin/plugin.json`，它也会被排除并给出警告；`enable` 无法改变这一点。

## 完全兼容

本节说明哪些行为与 Claude Code 相同。右列说明本分支为实现这一点所做的处理；如果某一行存在限制，会在上文“与 Claude Code 的差异”的同一领域下说明。

### 指令和规则

| 功能 | Claude Code | Codex 中的对应实现 | 状态 |
| --- | --- | --- | --- |
| 哪些文件算作指令 | `~/.claude/CLAUDE.md`、`~/.claude/rules/**/*.md`，以及项目中的 `CLAUDE.md`、`.claude/CLAUDE.md`、`.claude/rules/**/*.md`、`CLAUDE.local.md` | 相同的文件，原地读取 | 完成于 2026-11-17（`80c1279420`） |
| 项目文件的顺序 | 从文件系统顶层向下直到工作目录的每个目录 | 顺序相同，每个目录内也按上一行的顺序读取。在主目录中，`.claude` 是用户自己的配置，不会再次读取 | 完成于 2026-11-17（`80c1279420`） |
| 文件的呈现方式 | 以 `Contents of <path> (<kind>):` 为标题的小节，位于说明这些指令会覆盖默认行为的那一行下方 | 标题和这一行都相同 | 完成于 2026-11-17（`80c1279420`） |
| Frontmatter 和注释 | 会移除 YAML frontmatter 和 HTML 注释块（段落中的注释保留）；移除后为空的文件会被跳过 | 相同 | 完成于 2026-11-17（`80c1279420`） |
| `@<path>` 包含 | 在提及它的文件之后包含另一个文件（`@./x`、`@~/x`、`@/abs/x` 或 `@x`），沿引用链最多向下四层，不会识别代码块或行内代码中的包含语法，且只能包含文本类型的文件；可用于 `CLAUDE.md`、`CLAUDE.local.md` 以及适用于所有文件的规则；项目文件可以包含工作目录下的文件、`~/.claude/CLAUDE.md` 和用户规则中的任意文件 | 相同；工作目录之外的包含关系见“与 Claude Code 的差异”部分 | 完成于 2026-11-20（`f987126bd2`） |
| 规则 `paths:` 中的 glob | 采用 gitignore 语法，用户规则相对于工作目录，项目规则相对于包含 `.claude` 的目录；`{a,b}` 会被展开，较新版本（2.1.217）中受一定上限约束；可以是列表，也可以是用逗号分隔的字符串；格式错误的模式不会导致任何问题（2.1.207） | 相同；展开后会超过 1,024 个 glob 的模式，其分组按原样匹配，匹配器无法读取的 glob（`docs/{draft`、`[z-a]`）会被跳过，规则中的其他 glob 仍然生效 | 完成于 2026-11-21 |
| 哪些规则会等待文件被处理 | 带 `paths:` 的规则（用户规则，以及从文件系统顶层到工作目录的每个目录中的规则），以及工作目录下各级目录中的 `CLAUDE.md`、`.claude/CLAUDE.md`、`CLAUDE.local.md` 和规则；适用于工作目录内的文件，也包括通过符号链接路径访问到的文件（2.1.198） | 相同。解析文件路径中的 `..`；如果解析后的文件不在工作目录下，则按真实路径比较，两条路径中的符号链接都会被解析。工作目录上级目录中的规则也匹配该目录下其他位置的文件 | 完成于 2026-11-21 |
| 对话压缩后按需显示的文件 | 会被遗忘，下次处理它们所覆盖的文件时再次显示 | 相同 | 完成于 2026-11-20（`f987126bd2`） |
| 恢复会话后按需显示的文件 | 不会再次显示（2.1.287） | 相同。恢复或 fork 出的会话会从历史记录的标题中读回已经显示过的文件；历史记录在压缩后只保留压缩以来显示过的文件 | 完成于 2026-11-21 |
| 压缩后的项目指令和 `MEMORY.md` | 会再次读取，以便看到会话早些时候所做的编辑（2.1.311） | 相同。压缩重建上下文时会再次读取它们，下一次请求时再读取一次，如果此后内容有变化就重新显示；在后台运行的压缩会保留压缩开始时读取到的内容，直到下一次请求。用户自己的文件本来就会在每次请求时读取 | 完成于 2026-11-21 |
| 托管指令：`/etc/claude-code` 下的 `CLAUDE.md` 和 `.claude/rules`（macOS 上为 `/Library/Application Support/ClaudeCode`） | 最先加载；无法排除 | 相同。每次请求时都在用户文件之前读取，`claudeMdExcludes` 不会作用于它们 | 完成于 2026-12-01 |
| 通过 `--add-dir` 添加的目录中的指令文件（`CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD`） | 会被加载 | 对于通过 Codex 的 `--add-dir`（及其其他可写根目录）添加的目录同样如此。设置该变量后，会加载其中的 `CLAUDE.md`、`.claude/CLAUDE.md` 和无条件规则，但不加载 `CLAUDE.local.md` | 完成于 2026-12-01 |
| 位于自身仓库内的 Git worktree（`claude -w`） | 仓库中已提交的 `CLAUDE.md` 以及 worktree 上方的规则会被跳过，因为 worktree 有自己的 `CLAUDE.md` 和规则；`CLAUDE.local.md` 仍会读取 | 相同 | 完成于 2026-12-01 |
| `~/.claude/rules` 中文件的顺序 | 每个目录中的条目按名称排列（Node 的 `readdir` 会对它们排序；在 Bun 下则采用目录自身的顺序），子文件夹中的文件排在该子文件夹的位置 | 与 Node 上的 Claude Code 相同 | 完成于 2026-12-01 |

### 技能和斜杠命令

| 功能 | Claude Code | Codex 中的对应实现 | 状态 |
| --- | --- | --- | --- |
| 技能根目录 | `~/.claude/skills/`，以及从工作目录到仓库根目录的每个目录中的 `.claude/skills/` | 上述每个目录中都有一个用户技能根目录和一个仓库技能根目录，由 Codex 自己的技能加载器与 `~/.agents/skills`、`.agents/skills` 一并读取 | 完成于 2026-11-17（`80c1279420`） |
| `description` 缺失或为空 | 用正文第一条非空行代替，去掉其中的标题标记，并截断到 100 个字符 | 相同 | 完成于 2026-11-17（`2471894159`） |
| 没有 frontmatter 的 Claude `SKILL.md` | 会使用文件夹名称和正文第一条非空行作为描述来加载 | 对用户、项目、嵌套目录和 Claude 插件的技能根目录都相同 | 完成于 2026-11-22。**P1。** |
| Claude 技能或命令既没有描述，也没有正文 | 以 `Skill` 或 `Custom command` 作为描述 | Claude 技能和命令加载器中的行为相同 | 完成于 2026-11-22。**P2。** |
| `when_to_use` | 与描述一同显示 | 以 ` - <text>` 的形式追加到描述后 | 完成于 2026-11-17（`2471894159`） |
| 自定义命令 | `~/.claude/commands/<name>.md`，以及项目、到工作目录为止各目录中的 `.claude/commands/<name>.md` | 由同一个加载器原地加载为同名技能，因此它们会像技能一样被列出、调用和展开 | 完成于 2026-11-18（`c58a3409c6`） |
| 子目录中的命令 | 按路径命名，各目录名用 `:` 连接（`commands/git/commit.md` 为 `/git:commit`）；frontmatter 中的 `name` 会被忽略 | 相同 | 完成于 2026-11-18（`c58a3409c6`） |
| 命令子目录中的 `SKILL.md` | 该文件夹就是一条命令，名称取自其文件夹路径。该文件夹中的其他 Markdown 文件是它的资源；其下级文件夹中的文件又会成为命令 | 对用户、项目和插件的命令目录都相同。例如，`commands/git/audit/SKILL.md` 是 `/git:audit`，`commands/git/audit/docs/example.md` 是 `/git:audit:docs:example` | 完成于 2026-11-22。**P1。** |
| 插件的命令 | `<plugin>:<name>`，中间包含子目录；清单的 `commands` 单独指定的文件为 `<plugin>:<file name>` | 相同，作为技能处理（`commands/`，或清单的 `commands` 列出的目录和 Markdown 文件） | 完成于 2026-11-19（`3134f1b61a`），2026-11-21 |
| 命令的 frontmatter | 可选；模型看到的是 `description`，没有时为正文第一行；`disable-model-invocation: true` 会使其不出现在模型的列表中 | 相同 | 完成于 2026-11-18（`c58a3409c6`） |
| `/<name> <args>` | 调用技能或命令 | 在 TUI 中，可用于 Codex 列出的任何技能（包括 Claude Code 的技能和 Codex 自己的技能）。在 `/` 后输入名称后，斜杠弹出列表会在命令之后列出匹配的技能；按 Enter 或 Tab 可补全名称。消息会按输入内容原样发送，技能则按 `$<name>` 的方式附加 | 完成于 2026-11-17（`0d118bdf09`） |
| 模型为 `/<name> <args>` 获得的内容 | 去掉 frontmatter 的正文；当技能是目录时，开头为 `Base directory for this skill: <dir>` | 相同，前提是技能的 `SKILL.md` 是本机上的文件，且由 Codex 自己将其放入对话 | 完成于 2026-11-17（`0d118bdf09`） |
| `$ARGUMENTS`、`$ARGUMENTS[N]`、`$N` | 按输入原样给出的参数；第 N 个词，从 0 开始计数，按 shell 的规则拆词并处理引号。没有第 N 个词时，较新版本（2.1.210）会保留 `$ARGUMENTS[N]` 和 `$N` 的原样，因此 `awk` 程序中的 `$1` 或 `$B$2` 会保留下来；较新版本（2.1.233）还会让每个值只代入一次，不会再次读取它来替换占位符 | 相同 | 完成于 2026-11-21 |
| 命名参数 | `$<name>` 是 `arguments` frontmatter 中 `<name>` 所在位置的词（该字段可以是列表，也可以是用空格分隔的名称）；没有这样的词时为空 | 相同 | 完成于 2026-11-17（`0d118bdf09`） |
| frontmatter 值中包含 `: `（`description: Triggers include: X`） | 会为其加上引号，并重新读取 frontmatter（2.1.69） | 相同，对技能及其 `arguments` 都适用 | 完成于 2026-11-21 |
| 以 UTF-8 字节顺序标记开头的技能、命令或子代理文件 | 较新版本（2.1.239）会像没有该标记一样读取 | 相同，规则文件也是如此 | 完成于 2026-11-21 |
| 正文中没有占位符 | 参数会以 `ARGUMENTS: <args>` 的形式追加；在较新版本（2.1.210）中，如果仅有的占位符是 `$ARGUMENTS[N]` 或 `$N`，且不存在第 N 个词，也会这样追加 | 相同 | 完成于 2026-11-21 |
| `${CLAUDE_SKILL_DIR}` | 技能所在目录 | 相同，技能以 `$<name>` 形式提及时也是如此；这种提及会保持其余文本原样，包括 `$ARGUMENTS` | 完成于 2026-11-17（`0d118bdf09`） |
| 托管技能，以及通过 `--add-dir` 添加的目录中的技能 | 会被加载 | 相同。托管目录中的 `.claude/skills` 和 `.claude/commands`，以及通过 Codex 的 `--add-dir`（及其其他可写根目录）添加的目录中的 `.claude/skills`，都按项目的技能处理 | 完成于 2026-12-01 |
| frontmatter 中的 yes 和 no | 较新版本（2.1.218）会在技能和插件中把 `yes`、`no`、`on`、`off`、`1` 和 `0` 视为布尔值，不区分大小写，与 `true` 和 `false` 并列 | 相同 | 完成于 2026-12-01 |

### 钩子

| 功能 | Claude Code | Codex 中的对应项 | 状态 |
| --- | --- | --- | --- |
| `hooks` 键 | 事件，每个事件包含若干组，每组由一个 `matcher` 和多个处理程序组成；处理程序包含 `type`、`timeout`、`async`、`statusMessage`、`if`，以及其类型所需的字段（`command`；`prompt`、`model`；`url`、`headers`、`allowedEnvVars`） | 由 Codex 的钩子引擎从同样的三个设置文件中读取，采用相同的结构 | 完成于 2026-11-17（`80c1279420`） |
| `hooks` 下的格式错误条目（处理程序缺少 `command`、`matcher` 不是字符串、事件不是列表） | 会被忽略，文件中的其他钩子保留；`timeout` 接受任意正数秒 | 行为相同，但会给出警告；带小数的 `timeout` 会向上取整为整秒 | 完成于 2026-11-21 |
| 用户自己的钩子 | 无需逐个钩子询问即可运行 | 无需经过 Codex 针对每个钩子的信任提示即可运行 | 完成于 2026-11-17（`80c1279420`） |
| `CLAUDE_PROJECT_DIR` | 项目目录 | 工作目录 | 完成于 2026-11-17（`df06fbae01`） |
| 通过 stdin 传入的内容 | `cwd`、`hook_event_name`；工具事件包含 `tool_name`、`tool_input`、`tool_use_id` 和 `tool_response`；`UserPromptSubmit` 包含 `prompt`；`SessionStart` 包含 `source`（`startup`、`resume`、`clear`、`compact`）；`Stop` 包含 `stop_hook_active` 和 `last_assistant_message`；`SubagentStop` 包含 `agent_id`、`agent_type` 和 `agent_transcript_path`；子代理的钩子中包含 `agent_id` 和 `agent_type`；`Notification` 包含 `message`、`title` 和 `notification_type` | 字段相同 | 完成于 2026-11-17（`80c1279420`） |
| JSON 输出 | `PreToolUse` 使用 `hookSpecificOutput.permissionDecision`：`deny` 会阻止调用，`allow` 会在不询问的情况下运行调用，`ask` 会就此询问，`updatedInput` 会修改其输入；`PreToolUse`、`Stop`、`SubagentStop`、`UserPromptSubmit` 和 `PostToolUse` 使用带 `reason` 的 `decision: "block"`，`PreToolUse` 还支持旧版的 `decision: "approve"`；`SessionStart`、`SubagentStart`、`UserPromptSubmit`、`PreToolUse` 和 `PostToolUse` 使用 `additionalContext`；此外还有 `systemMessage`、`continue`、`stopReason` 和 `suppressOutput` | 这些行为在 Codex 中相同；Codex 拒绝接受的部分见“留给 jjcn”。即使调用被允许，仍会像在 Claude Code 中一样受到设置文件中拒绝和询问规则的约束 | 完成于 2026-11-20（`f987126bd2`） |
| 普通 stdout | 作为 `SessionStart` 和 `UserPromptSubmit` 的上下文 | 相同 | 完成于 2026-11-17（`80c1279420`） |
| 启用 Claude 工具集时的工具事件 | Claude Code 的工具名称、输入和 `tool_response` | `Bash`、`Read`、`Write`、`Edit`、`Glob`、`Grep`、`WebFetch`、`WebSearch`、`TodoWrite`、`AskUserQuestion`、`Agent` 和 `Skill` 是这些工具自身的名称：钩子输入携带该名称和 Claude Code 的输入（`command`、`timeout`、`description`；`file_path`、`old_string`、`new_string`；……），其中 `Read`、`Write` 和 `Edit` 的 `file_path` 会按 Claude Code 的做法转为绝对路径，`PostToolUse` 会得到 Claude Code 的 `tool_response`（`Bash` 为 `stdout`、`stderr`、`interrupted`；`WebFetch` 为 `bytes`、`code`、`codeText`、`result`、`durationMs`、`url`；`WebSearch` 为 `query`、`results`、`durationSeconds`） | 完成于 2026-11-17（`c14ae9210a`）；`file_path` 绝对路径化完成于 2026-11-21 |
| 以非零退出码退出的 shell 命令 | 会被视为失败，此时会运行 `PostToolUseFailure`，其 `error` 设为 `Exit code N`，并附带输出，而不运行 `PostToolUse` | 设置文件中的钩子行为相同。`additionalContext` 或退出码为 2 时的 stderr 会传给模型 | 完成于 2026-11-17（`df06fbae01`） |
| 运行期间被取消的工具调用 | 不会运行 `PostToolUseFailure` 钩子，中断信息改由工具结果携带 | 相同 | 完成于 2026-11-21 |
| `Notification` 和 `StopFailure` | 在后台运行；其输出会被忽略 | 相同。匹配器针对 `notification_type` 或错误类型匹配 | 完成于 2026-11-17（`df06fbae01`） |
| `if` | 带 `if` 的处理程序仅对其权限规则覆盖的工具调用运行（`PreToolUse`、`PostToolUse`、`PostToolUseFailure`、`PermissionRequest`），绝不会对其他事件运行 | 相同。规则中的工具会与匹配该调用所用的名称比较。对于 Claude Code 会匹配内容的工具，规则内容也同样匹配：`Bash(git *)` 会与命令行中的每条简单命令匹配，包括拒绝规则会匹配到的形式（`sudo git push` 和 `"git" push` 会触发该钩子），也包括嵌套在命令替换、反引号、子 shell、命令组和控制流中的命令，因此 `echo $(date)` 不会触发该钩子（无法拆分的命令，例如带有未闭合引号的命令，会触发该钩子）；`Read`、`Edit` 和 `Write` 会按路径规则的匹配方式与 `file_path` 匹配（工作目录下任意深度的 `.env`、仅在顶层匹配的 `src/**`、主目录中的 `~/.ssh/**`、绝对路径 `//etc/**`）；`Glob` 和 `Grep` 与 `pattern` 匹配；对于其他任何工具，规则内容永远不会匹配 | 完成于 2026-11-19（`358f5dc8ca`）；嵌套命令、词、包装器和路径完成于 2026-11-21 |
| 设置文件中的 `once` | 不起作用，因为它只适用于技能 frontmatter 中的钩子 | 不起作用 | 完成于 2026-11-19（`358f5dc8ca`） |
| `type: "prompt"` 和 `type: "agent"` 的判定结果 | 模型会读取处理程序的 `prompt`，用钩子输入替换 `$ARGUMENTS`（如果 `prompt` 中未提及 `$ARGUMENTS`，则把钩子输入以 `ARGUMENTS: ...` 的形式附在 `prompt` 之后），并回答 `{"ok": true}` 或 `{"ok": false, "reason": "..."}`。`prompt` 可以是一个必须成立的条件（“所有单元测试都通过”），也可以是一条说明应阻止或允许哪些操作的规则（“阻止任何读取 `.env` 文件的 Bash 命令”）。如果回答不是上述 JSON，或者发生错误或超时（`prompt` 为 30 秒，`agent` 为 60 秒，或者采用处理程序自身的 `timeout`），则不会阻止 | 相同；模型会被告知如何理解这两类内容。条件不满足时的行为见“差异” | 完成于 2026-11-21 |
| `type: "http"` | 钩子输入会通过 POST 以 JSON 形式发送到 `url`，服务器返回的 JSON 对象（或空响应体）会像命令的 stdout 一样被读取。2xx 之外的响应、请求失败、响应体不是 JSON 对象以及超时（600 秒，或 `timeout`）都属于错误，但不会阻止操作 | 相同 | 完成于 2026-11-19（`57b49d1405`） |
| `type: "http"`：headers | `headers` 的值可以引用环境变量（`$NAME`、`${NAME}`），只有名称位于处理程序的 `allowedEnvVars` 中的变量才会被填入，其余留空 | 相同 | 完成于 2026-11-19（`57b49d1405`） |
| `type: "http"`：限制 | 设置文件中的 `allowedHttpHookUrls` 和 `httpHookAllowedEnvVars` 会限制任何处理程序可使用的 URL 和变量（多个文件中的列表会合并）；不会跟随重定向；如果该主机未配置代理，解析到私有地址或链路本地地址的主机会被拒绝，回环地址除外；`http` 处理程序不会针对 `SessionStart` 运行 | 相同 | 完成于 2026-11-19（`57b49d1405`） |
| 已启用插件的钩子 | 无需询问即可运行 | 对于用户自己的 `~/.claude/settings.json` 所启用的插件，行为相同。这些钩子能看到 `CLAUDE_PLUGIN_ROOT`（安装路径）、`CLAUDE_PLUGIN_DATA`、`CLAUDE_PROJECT_DIR` 和 `CLAUDE_CODE_ENTRYPOINT` | 完成于 2026-11-18（`471d20cf39`） |
| 插件钩子文件中的 `http` 处理程序 | 在设置文件的 `allowedHttpHookUrls` 和 `httpHookAllowedEnvVars` 范围内运行 | 对 Claude Code 插件而言相同；Codex 插件的钩子文件沿用 Codex 的格式，其中没有 `http` 处理程序 | 完成于 2026-11-21 |
| 事件 | `PreToolUse`、`PostToolUse` 和 `PermissionRequest`（匹配器：工具名称）、`UserPromptSubmit`、`SessionStart`（匹配器：`source`）、`SessionEnd`、`Stop`、`SubagentStart` 和 `SubagentStop`（匹配器：代理类型）、`PreCompact` 和 `PostCompact`（匹配器：`manual` 或 `auto`） | Codex 自身的钩子引擎中也有相同事件，在 Codex 的同名时机运行 | 完成于 2026-11-17（`80c1279420`） |
| 由名称组成的 `matcher` | 仅允许字母、数字、`_`、`-`、空格、`,` 和 `\|`：由 `\|` 或 `,` 分隔的精确名称列表，名称两侧的空格会被忽略（`Edit, Write`、`code-reviewer`、`mcp__brave-search`）；`StopFailure` 保留更窄的字符集，即字母、数字、`_` 和 `\|` | 相同 | 完成于 2026-11-21 |
| 命令处理程序的时限 | 600 秒，或采用处理程序自身的 `timeout` | 相同 | 完成于 2026-11-17（`80c1279420`） |
| 命令处理程序在后台留下一个仍保持其输出打开的进程（`some-daemon &`） | 在其自身进程退出后不久结束，后台进程继续运行 | 相同。钩子会再读取输出 200 毫秒，随后结束，但不会终止该进程 | 完成于 2026-11-21 |
| 同一事件的处理程序 | 并行运行 | 相同 | 完成于 2026-11-17（`80c1279420`） |
| 不带原因的阻止（`decision: "block"` 没有 `reason`，`permissionDecision: "deny"` 没有 `permissionDecisionReason`） | 会阻止，原因设为 `Blocked by hook` | 相同 | 完成于 2026-11-20（`f987126bd2`） |
| 钩子的 JSON 输出中程序不认识的字段（来自后续版本的字段，或属于另一事件的 `hookSpecificOutput`） | 会被忽略；输出的其余部分仍然生效 | 相同 | 完成于 2026-11-20（`f987126bd2`） |
| 多个 `PreToolUse` 钩子给出不同决定时 | 阻止优先于询问，询问优先于允许 | 相同 | 完成于 2026-11-20（`f987126bd2`） |
| 两个相同的处理程序（命令和 `if` 相同；提示词相同；URL 相同），位于设置文件中或同一个插件内 | 只运行一次，保留其中最后一个 | 相同 | 完成于 2026-11-20（`f987126bd2`） |
| 运行命令处理程序的 shell | `/bin/sh -c`（Windows 上为 Git Bash） | Claude Code 的设置文件和插件的钩子使用 `/bin/sh -c`；Codex 自身的钩子沿用用户的 shell | 完成于 2026-11-20（`f987126bd2`） |
| 命令处理程序从 stdin 得到的内容 | JSON 输入和一个换行符 | 相同 | 完成于 2026-11-20（`f987126bd2`） |
| 退出码既不是 0 也不是 2 的钩子 | 会报出一个不会阻止操作的错误，并显示钩子 stderr 的第一行 | 相同（`hook exited with code N: <line>`）；请求失败或超时的 `prompt` 或 `agent` 钩子，也会以同样方式显示其错误 | 完成于 2026-11-21 |
| 会话的工作目录消失时（工作树已被删除）命令处理程序的运行位置 | 在项目目录中；否则在主目录中 | 相同 | 完成于 2026-11-21 |
| `Elicitation` 和 `ElicitationResult` | 当 MCP 服务器请求用户输入时运行，并按服务器名称匹配；`Elicitation` 钩子可以代表用户作答（在退出码为 0 时，`hookSpecificOutput.action` 为 `accept` 并提供 `content`，或为 `decline`、`cancel`），此时不会出现对话框，也不会运行 `ElicitationResult` 钩子；`ElicitationResult` 钩子可以修改或阻止用户的回答。退出码为 2 或 `"decision": "block"` 表示拒绝，一个钩子的拒绝优先于另一个钩子的回答 | 相同。Codex 自身的 `openai/userVerification` 请求在到达钩子时不带 `mode` | 完成于 2026-12-01 |
| 来自插件钩子的 `Notification`、`PostToolUseFailure`、`StopFailure`、`CwdChanged`、`ConfigChange`、`Elicitation` 和 `ElicitationResult` | 会运行 | 对用户启用的插件而言相同，无论来自其钩子文件还是其清单 | 完成于 2026-12-01 |
| 命令处理程序上的 `shell`（`bash`、`powershell`） | 选择 shell | 在 macOS 和 Linux 上相同。Claude Code 文件的钩子使用 `/bin/sh -c` 运行，`"bash"` 在这些系统上就是此含义；`"powershell"` 用于 Windows，而此处 Codex 不在 Windows 上运行 | 完成于 2026-12-01 |
| `args`（不经 shell 运行的命令） | 较新版本（2.1.139）中，`args` 会将命令作为程序直接启动，并带上这些参数，每个参数均按书写原样传入，`${...}` 占位符会被填充 | 相同 | 完成于 2026-12-01 |
| `prompt` 和 `agent` 处理程序的限制 | 同一事件的 `prompt` 和 `agent` 处理程序最多同时运行 12 个；其余处理程序会在正在运行的处理程序结束后启动，时限从那时起开始计算 | 相同 | 完成于 2026-12-01 |
| `type: "http"`：`headers` 中的 `Content-Length` 和 `Transfer-Encoding` | 较新版本（2.1.326）会忽略它们，因为长度由请求体决定 | 相同。它们不会被包含在请求中 | 完成于 2026-12-01 |
| `type: "http"`：`NO_PROXY` | 被 `NO_PROXY` 排除在代理之外的主机会再次接受私有地址检查 | 相同，遵循 Claude Code 对 `no_proxy` 和 `NO_PROXY` 的规则；此类请求不使用代理，直接发往已检查的地址 | 完成于 2026-12-01 |

### Claude 工具集

| 功能 | Claude Code | Codex 中的对应实现 | 状态 |
| --- | --- | --- | --- |
| `Bash`、`Read`、`Write`、`Edit`、`Glob`、`Grep`、`WebSearch`、`WebFetch`、`TodoWrite`、`AskUserQuestion`、`Agent` 和 `Skill` 的参数、描述和结果文本 | Claude Code 自身的实现 | 实现相同：由位于“各工具的实现方式”一章所述 Codex 工具之上的封装层生成，其他章节单独说明的参数和文本除外 | 完成于 2026-11-18（`c14ae9210a`）、`092e61dcc8`、`5e56c5502a`、`bf914e9b33` |
| `Bash`：`timeout` | 单位为毫秒，默认 2 分钟，最大 10 分钟 | 相同；达到上限时的行为，以及改变这一上限的变量，见“留给 jjcn” | 完成于 2026-11-17（`c14ae9210a`） |
| `Bash`：停止命令 | 被终止的命令（在停止时、Claude Code 退出时，以及在不把它转入后台的版本中达到超时时）会连同整棵进程树一起被终止（tree-kill），因此运行在 `timeout` 或 `setsid` 下的进程也会停止 | 实现相同，超时时也是如此。在向该进程组发送信号之前，会先找出由该命令派生、且已转入独立进程组或会话的所有进程，然后将其连同该命令所在的进程组一并终止；与 Claude Code 一样，父进程已经退出的进程（守护进程）不会被触及 | 完成于 2026-12-01 |
| `Bash`：结果 | 输出会去除首尾空白；命令失败时给出 `Exit code N` 和输出；没有输出时给出 `(Bash completed with no output)` | 相同 | 完成于 2026-11-17（`c14ae9210a`） |
| `Bash`：zsh 下以 `=` 开头的词 | 较新版本（2.1.328）在运行命令时关闭 zsh 的 `EQUALS` 选项，因此 `[ a == b ]` 和 `echo ====` 可以正常工作，`=cmd` 也不会被展开为命令的路径 | 实现相同。审批通过后，zsh 执行命令时会在命令前加上 `setopt NO_EQUALS`，因此审批提示、命令规则和 TUI 显示的都是原样给出的命令 | 完成于 2026-11-21 |
| `Read`：读取 | 从 1 开始的 `N<TAB>line` 编号；文件在限制范围内时读取整个文件（未提供 `limit` 时为 256 KB，25,000 个 token）；二进制文件和目录会被拒绝；会给出空文件和短文件提示 | 相同 | 完成于 2026-11-17（`c14ae9210a`） |
| `Read`：对未变化文件的同一范围再次读取 | 会再次读取（较新版本为 2.1.317；参考源码返回 `File unchanged since last read`） | 相同 | 完成于 2026-11-17（`c14ae9210a`） |
| `Read`：notebook | 每个单元格都表示为 `<cell id="...">`，并带上其类型或语言，随后是它的输出：文本、图像、错误的 traceback；超过 10,000 个字符的输出会替换为一条 `jq` 命令；读取到的单元格仍受 256 KB 和 25,000 个 token 的限制 | 相同；只有接受图像的模型才会得到图像 | 完成于 2026-11-20（`897f7f4914`） |
| `Edit`：匹配 | 精确匹配；找不到 `old_string`，或它出现多次且未指定 `replace_all` 时，会拒绝操作 | 相同 | 完成于 2026-11-17（`c14ae9210a`） |
| `Write`、`Edit`：读取后文件发生变化 | 拒绝操作，除非文件曾被完整读取（或写入）且内容仍然相同，无论修改时间如何；较新版本（2.1.295）还会拒绝内容已变化、但修改时间未变的文件。该次调用的 `PostToolUse` 钩子写入文件的内容（例如格式化工具）算作本次调用写入。最近使用过的 100 个文件会被记住，已被遗忘的文件必须重新读取 | 相同；只读取过一部分的文件，如果修改时间或大小与原来不同，就算发生变化 | 完成于 2026-11-21 |
| `Glob`：结果 | 按修改时间排序，最早的在前，保留前 100 个文件并附截断说明；包含隐藏文件和被忽略的文件；工作目录内的路径会缩短；无结果时返回 `No files found`；较新版本（2.1.317）在搜索达到时间上限时会说明找到的文件不完整 | 相同 | 完成于 2026-11-18（`092e61dcc8`）；时间限制完成于 2026-11-21 |
| `Grep`：选项与输出 | `output_mode`、`-i`、`-n`、`-A`、`-B`、`-C`、`context`、`multiline`、`glob`、`type`；`head_limit`（默认 250，为 0 时返回全部）和 `offset`，并附分页提示；会搜索隐藏文件，跳过 VCS 目录，使用 `--max-columns 500`；返回 `Found N files`、`No files found`（其他模式下为 `No matches found`）、`Found N total occurrences across M files.`；搜索在 20 秒后停止，较新版本（2.1.317）会说明届时找到的结果不完整；较新版本按路径对各行和计数排序，使 `offset` 在同一顺序中翻页（2.1.327），每一页都给出整个搜索的总计数（2.1.208），并在 `offset` 超过最后一个结果时给出说明，而不是报告没有匹配（2.1.210） | 相同 | 完成于 2026-11-18（`092e61dcc8`）；分页和时间限制完成于 2026-11-21 |
| `WebFetch`：检查与限制 | URL 不超过 2000 个字符，不含凭据，主机名包含点号；HTTP 升级为 HTTPS；同站重定向（添加或移除 `www.`）最多跟随 10 次，其他重定向会报告出来；大小上限为 10 MB；HTML 转换为 Markdown；交给次级模型的内容为 100,000 个字符，并遵循其提示词中的引用规则；预先批准的主机上的 Markdown 页面会原样返回 | 相同 | 完成于 2026-11-18（`5e56c5502a`） |
| `WebFetch`：次级模型未返回文本 | 较新版本（2.1.321）会让调用失败，并返回说明这一情况的错误；在此之前，`No response from model` 会作为页面内容返回 | 调用会失败，错误信息会建议使用更聚焦的提示词，或通过 `Bash` 调用 `curl` | 完成于 2026-11-21 |
| `WebSearch`：参数 | `query` 至少 2 个字符；`allowed_domains` 和 `blocked_domains` 只能二选一，不能同时提供 | 相同，其中 `allowed_domains` 作为搜索的域名过滤器发送，`blocked_domains` 则作为 `-site:` 运算符发送 | 完成于 2026-11-18（`5e56c5502a`） |
| `TodoWrite`：校验 | 每一项都有 `content`、`status` 和 `activeForm`，且 `content` 与 `activeForm` 都不能为空 | 相同；正在进行的步骤会显示其 `activeForm` | 完成于 2026-11-18（`bf914e9b33`） |
| `AskUserQuestion`：结构 | 包含 1–4 个问题，每个问题有 `question`、`header` 和 2–4 个选项；问题和标签均不能重复；答案以 `"question"="answer"` 的形式给出，并带有 `user notes:`；不会提供给子代理 | 相同 | 完成于 2026-11-18（`bf914e9b33`） |
| `Agent`：类型 | 描述中会列出每种代理类型及其工具；遇到未知类型时会返回 Claude Code 的消息 | 相同，其中 `general-purpose` 是 Codex 的默认角色 | 完成于 2026-11-18（`bf914e9b33`） |
| `Grep`：ripgrep 失败且没有结果（模式无效、路径无法读取） | 从 2.1.208 起，会返回 ripgrep 的消息；在此之前，会报告没有匹配 | 模型会收到 ripgrep 的消息 | 完成于 2026-11-18（`092e61dcc8`） |
| `Edit`：非 UTF-8 文件 | 会拒绝操作 | 相同 | 完成于 2026-11-17（`c14ae9210a`） |
| `Edit`：`old_string` 为空 | 会创建文件，或向空文件中填入内容 | 相同 | 完成于 2026-11-17（`c14ae9210a`） |
| `TodoWrite`：完成状态与钩子载荷 | 只包含已完成项的列表会被清空。钩子会收到旧列表和提交的列表，分别对应 `oldTodos` 和 `newTodos` | Claude 工具封装层会跟踪活动会话中的列表，并把可见计划的更新委托出去。全部项都已完成的列表会清空可见计划，并在该次调用中仍以 `newTodos` 的形式提供 | 完成于 2026-11-22。**P1**。 |
| `Read`、`Edit`、`Glob`、`Grep`：路径不存在 | 会提示一个相似的路径（`Did you mean ...?`） | 实现相同。如果模型省略了所在目录，就提示工作目录下的该路径；否则对于 `Read` 和 `Edit`，提示另一个扩展名的同名文件。该行为在本地执行器上提供 | 完成于 2026-12-01 |
| `Edit` 用于 notebook 时 | 会拒绝操作，建议改用 `NotebookEdit` | 相同 | 完成于 2026-12-01 |
| `AskUserQuestion` 在 Plan 模式之外 | 在所有权限模式下都会询问 | 在用户可选的两种模式（Default 和 Plan）下都相同 | 完成于 2026-12-01 |
| `Bash`：哪些退出码算失败 | 除 0 以外的退出码都算失败，但 `grep`、`rg`、`find`、`diff`、`test` 和 `[` 的退出码 1 除外，它算作结果 | 相同，由命令中的最后一个程序决定，并且含 `&&` 的命令按通常方式理解 | 完成于 2026-12-01 |
| `Read`：非 UTF-8 文本 | 带字节顺序标记的 UTF-16 文本可以读取 | 相同。以 UTF-16 字节顺序标记开头的文件按 UTF-16 读取；其他文本按 UTF-8 读取，无法解码的内容用替换字符表示 | 完成于 2026-12-01 |
| `Write`、`Edit`：钩子的 `tool_response` | 变更放在 `structuredPatch` 中 | 相同。给出带三行上下文的行级 diff 的各个 hunk，新文件时为空 | 完成于 2026-12-01 |
| `Grep`：文件顺序 | 最新的在前；修改时间相同的文件按名称排序 | 相同。ripgrep 在其所有线程上搜索，之后按修改时间和名称对文件排序 | 完成于 2026-12-01 |

### 权限规则（启用 Claude 工具集时）

| 功能 | Claude Code | Codex 中的对应实现 | 状态 |
| --- | --- | --- | --- |
| 来源 | `~/.claude/settings.json`、`.claude/settings.json` 和 `.claude/settings.local.json` 中的 `permissions.allow`、`ask` 和 `deny` | 相同的三个文件 | 完成于 2026-11-18（`6c5d824b9f`） |
| 优先级 | 拒绝优先于询问，询问优先于允许；针对整个工具的规则（`Bash`、`WebSearch`）在检查拒绝和询问时最先查看，在检查允许时最后查看 | 相同 | 完成于 2026-11-18（`6c5d824b9f`） |
| 被整体拒绝的工具（`WebSearch`、`mcp__<server>`、`mcp__<server>__*`、`mcp__<server>__<tool>`） | 完全不提供给模型 | 相同。该工具会从提供给模型的工具中移除，MCP 工具也包括在内；带内容的拒绝规则（`Bash(rm *)`）不会移除任何工具；拒绝 `Bash` 时，`Glob` 和 `Grep` 仍然保留 | 完成于 2026-11-21 |
| `Bash(...)` | 精确命令；旧式前缀 `npm run:*`（匹配该词本身，或该词后跟一个空格的情况，在 `xargs` 之后也适用）；或带 `*` 通配符的模式（`git * main`；`\*` 表示字面意义的星号；末尾单独的一个 ` *` 也能匹配命令本身） | 相同 | 完成于 2026-11-18（`6c5d824b9f`） |
| 复合命令 | 在引号之外按 `&&`、`\|\|`、`;`、`\|`、`\|&`、`&` 和换行拆分，剔除 heredoc 正文，并丢弃 `cd <working directory>` 这一片段；任一片段命中拒绝或询问规则，整个命令就由该规则决定；只有当所有片段都被允许（或整个命令命中精确规则）时，允许规则才会放行。拒绝和询问规则还会检查嵌套在命令替换、进程替换、反引号、子 shell、命令组，以及 `if`、`for`、`while` 和 `case` 主体中的命令（`echo "$(git clean -f)"` 会命中 `Bash(git clean *)`） | 相同 | 完成于 2026-11-18（`6c5d824b9f`）；嵌套命令完成于 2026-11-21 |
| 匹配前丢弃的内容 | 输出到普通文件的重定向、安全的变量赋值（`LANG=C`、`NODE_ENV=...`，即 Claude Code 保留的那份列表）以及位于开头的包装命令 `timeout`、`time`、`nice`、`stdbuf`、`nohup`，以及内建命令 `command`（`command -v` 除外）和 `builtin`，还有 zsh 的 `noglob`，都会先被丢弃；单词之间的多余空白按一个空格计算。拒绝和询问规则会丢弃任何变量赋值，不论其值是什么（`TZ="$HOME" rm`），按 shell 的方式解析带引号和转义的词（`"rm"`、`\rm`），并且还会连同选项一起穿透 `!`、`sudo`、`doas`、`env`、`exec`、`watch`、`ionice`、`setsid` 和 `flock` 继续检查 | 相同 | 完成于 2026-11-18（`6c5d824b9f`）；词与包装命令完成于 2026-11-21 |
| 命令允许规则的限制 | 前缀或通配符形式的允许规则永远不会匹配仍像复合命令的片段 | 相同 | 完成于 2026-11-18（`6c5d824b9f`） |
| `Read(...)` 和 `Edit(...)` | 采用 gitignore 模式，比较时不区分大小写。`//path` 表示绝对路径，`~/path` 位于主目录，`/path` 相对于设置文件所在的根目录（用户文件为 `~/.claude`），其他任何形式（`*.env`、`./src/**`）相对于工作目录；不含斜杠的模式可在任意层级匹配。`dir/**` 覆盖该目录及其中的所有内容。在允许规则中，单个目录（`Edit(src/**)`）只作用于顶层（`<cwd>/src`，较新版本 2.1.214）；在拒绝或询问规则中则可在任意深度匹配；`/**`、`~/**` 和 `//**` 覆盖各自锚点下的所有内容 | 相同 | 完成于 2026-11-18（`6c5d824b9f`）；锚点完成于 2026-11-21 |
| 无法构成可用 glob 的 `Read(...)` 或 `Edit(...)` 模式 | 较新版本（2.1.260）中，拒绝或询问规则会防护按字面写出的路径；允许规则则不批准任何内容 | 相同，并且日志中会写明该规则。哪些模式会失败，取决于所用的模式库。在这里，未闭合的 `[` 会按字面读取，而未闭合的 `{`、单独的 `}` 或反向区间（`[z-a]`）会失败 | 完成于 2026-11-21 |
| 路径规则作用于哪些工具 | `Read` 规则作用于 `Read`、`Glob` 和 `Grep`，`Glob` 和 `Grep` 会排除 `Read` 拒绝规则覆盖的文件；`Edit` 规则作用于 `Edit` 和 `Write`（带路径的 `Write(...)` 规则不起作用）；`Edit` 的允许规则也会允许读取 | 相同；拒绝规则覆盖的文件由 ripgrep 的 glob 排除（比较时不区分大小写），随后在要搜索的目录中执行搜索 | 完成于 2026-11-18（`6c5d824b9f`）。`Glob` 和 `Grep` 会在搜索前把相关的 `Read` 排除项传给 ripgrep |
| `WebFetch(domain:<host>)` | URL 的主机名，去掉末尾的点后不区分大小写地比较 | 相同 | 完成于 2026-11-18（`6c5d824b9f`） |
| 带 `*` 的 `WebFetch(domain:...)` 规则 | `*.example.com` 覆盖子域名，`*` 覆盖所有主机，其他星号只能匹配单个标签 | 对 Claude WebFetch 工具而言相同。拒绝规则仍然优先于询问和允许 | 完成于 2026-11-22。**P0。** |
| `mcp__<server>__<tool>`、`mcp__<server>`、`mcp__<server>__*` | 一个 MCP 工具，或某个服务器的所有工具 | 相同；Codex 的 MCP 工具也按相同名称检查。服务器名称中含 `__` 时有所不同（见“差异”） | 完成于 2026-11-18（`6c5d824b9f`） |
| `Agent(<type>)` 作为拒绝规则，`Task` 视作 `Agent` | 该类型会被拒绝 | 决策相同，但使用该层自身的拒绝文本 | 完成于 2026-11-18（`4e25eb7045`） |
| 被拒绝的调用 | 模型会收到拒绝提示（`Permission to use Bash with command ... has been denied.`、`Permission to read ... has been denied.`、……） | 文本相同 | 完成于 2026-11-18（`6c5d824b9f`） |
| 无人可问时的 `ask` | 在无人可问的会话中，调用会直接失败，不发出询问 | 审批策略无法询问时拒绝（`never`，或未启用规则审批的 `granular`） | 完成于 2026-11-18（`6c5d824b9f`） |
| `Agent(<type>)` | 只能作为拒绝规则使用，用于移除该类型；作为允许或询问规则时不起作用 | 相同 | 完成于 2026-12-01 |

### 设置、子代理与 MCP 服务器

| 功能 | Claude Code | Codex 中的对应实现 | 状态 |
| --- | --- | --- | --- |
| 设置文件中的 `env` | 先读用户文件，再读项目文件和本地文件，后面的文件优先 | 顺序相同 | 完成于 2026-11-17（`80c1279420`） |
| 从子目录访问仓库根目录的 `.claude/settings.local.json` | 较新版本（2.1.211）会把本地文件保留在 Git 仓库的根目录（从链接工作树访问时，即主检出目录的根目录），并从其下任意目录读取它，同时还会读取较早版本留在工作目录中的那份文件。两份文件都设置同一个键时，根目录的文件优先；两者的权限规则都生效；`/path` 规则仍从工作目录开始计算。如果处于仓库之外、根目录是主目录，或在 Windows 上，或者根目录、其 `.git` 或其 `.claude` 不属于该用户，该文件只保留在工作目录中。`.claude/settings.json` 只从工作目录读取 | 相同，覆盖本 fork 读取的设置文件的每一部分：钩子、`env`、`effortLevel`、权限规则、已启用的插件和 MCP 审批，以及自动记忆 | 完成于 2026-11-21 |
| 子代理文件 | `~/.claude/agents/**/*.md` 和 `.claude/agents/**/*.md`，其中 frontmatter 包含 `name` 和 `description`，正文作为提示词；项目级文件优先于用户级文件。项目级文件从工作目录开始逐层向上查找至仓库根目录（仓库之外则到主目录为止），最近者优先；没有 `.claude/agents` 的链接工作树会采用其主检出目录中的文件 | 相同；被标记为不受信任的项目不会提供任何子代理（见“不打算做”） | 完成于 2026-11-17（`80c1279420`）；不受信任的项目完成于 2026-11-21；工作目录之上的目录完成于 2026-11-21 |
| 代理目录中的其他 Markdown 文件（如 README、笔记） | 直接略过，不发出警告。没有 `name`（或没有 `description`）的文件不算子代理 | 相同；这类文件只会记录在调试日志中 | 完成于 2026-11-21 |
| 子代理中不是合法 YAML 的 frontmatter | 某个值包含 `: ` 或其他会被 YAML 当作语法的字符时，会给该值加上引号并重新读取 frontmatter，因此 `description: Use this agent when: ...` 可以加载；未加引号的数字或布尔值（`name: 3000`）按文本处理（2.1.47） | 相同；本身就是合法 YAML 的值（如 `[a, b]` 这样的列表）不加引号 | 完成于 2026-11-21 |
| 启用 Claude 工具集时，子代理的 `tools` 列表 | 省略或为 `*` 时，子代理可以拥有所有工具；为空时则一个也没有；`disallowedTools` 中的工具会被移除，其中 `Bash(git *)` 会移除整个 `Bash`；`Task` 计作 `Agent`；整个 MCP 服务器写作 `mcp__<server>` 或 `mcp__<server>__*`（即名称以 `mcp__<server>__` 开头的所有工具），而 `disallowedTools` 可以用 `mcp__*` 移除所有 MCP 工具 | 相同。每次构建代理的工具集时都会从子代理文件读取该列表，并在加入 MCP 工具和动态工具之后应用 | 完成于 2026-11-18（`bf914e9b33`）；整个 MCP 服务器完成于 2026-11-21 |
| 插件的代理 | `<plugin>:<name>`，代理目录中的子目录会插在两者之间；`name` 默认为文件名，`description` 默认为 `Agent from <plugin> plugin`；正文可以使用 `${CLAUDE_PLUGIN_ROOT}` 和 `${user_config.KEY}`（敏感选项只显示名称，不显示值）；同名的用户级或项目级代理优先 | 相同，以角色形式提供 | 完成于 2026-11-19（`4ff3147125`） |
| 用户的 MCP 服务器 | `~/.claude.json` 中的 `mcpServers` | 相同 | 完成于 2026-11-17（`80c1279420`） |
| 项目的 MCP 服务器 | 工作目录及其上层目录中的 `.mcp.json` 文件，不包含文件系统根目录，较近者优先；其中的服务器只有在通过 `enabledMcpjsonServers` 或 `enableAllProjectMcpServers` 批准，且未列入 `disabledMcpjsonServers` 时才会采用；之后是 `~/.claude.json` 为该项目保留的服务器，后者优先；在 `/mcp` 中关闭的服务器（`~/.claude.json` 中该项目条目的 `disabledMcpServers`）会被排除。项目条目采用仓库主检出目录的条目；对于 `.git` 文件具有 `git worktree add` 所生成形态的链接工作树也是如此 | 相同 | 完成于 2026-11-20（`f987126bd2`）；链接工作树完成于 2026-11-21 |
| 服务器声明中的变量 | `${VAR}` 和 `${VAR:-default}` 会在 `command`、`args`、`env`、`url` 和 `headers` 中展开；未设置且没有默认值的变量保持原样 | 相同 | 完成于 2026-11-17（`80c1279420`） |
| 远程服务器的 `headers` | 每个发往该服务器的请求都会带上这些请求头 | 相同。它们会成为服务器的 `http_headers`，无论是 `~/.claude.json`、`.mcp.json` 还是 Claude Code 插件中的服务器 | 完成于 2026-11-21 |
| 服务器的 `timeout` | 该服务器每次工具调用的时间限制，单位为毫秒；小于 1000 的值会被忽略 | 相同。它会成为服务器的 `tool_timeout_sec`。没有设置它时适用的规则见“与 Claude Code 的差异” | 完成于 2026-11-21 |
| `MCP_TIMEOUT`、`MCP_TOOL_TIMEOUT` | 服务器启动的时限，以及未自行设置 `timeout` 的服务器每次工具调用的时限，单位为毫秒（按 `parseInt` 的方式读取，未设置、为零或非数字的值会沿用默认值）；这两个值从环境中读取，设置文件中的 `env` 会追加到该环境 | `~/.claude.json`、`.mcp.json` 和 Claude Code 插件中的服务器也是如此。服务器声明中两项都未设置时，它们会成为该服务器的 `startup_timeout_sec` 和 `tool_timeout_sec`；设置文件中的 `env`（项目设置中的 `env` 要等 Codex 信任该项目后才生效）优先于 Codex 自身的环境。Codex 自身的服务器会保留其配置 | 完成于 2026-11-21 |
| 设置文件、`~/.claude.json` 和 `.mcp.json` 的读取方式 | 开头的 UTF-8 字节顺序标记会被忽略；作为 FIFO 或指向设备的链接的 `.mcp.json` 不会被读取（2.1.257） | 相同。不是普通文件的文件按缺失处理，并在日志中给出警告；超过 16 MiB 的文件则会报错 | 完成于 2026-11-21 |
| 托管子代理，以及通过 `--add-dir` 添加的目录中的子代理 | 会被加载：托管目录的 `.claude/agents` 优先于项目的 `.claude/agents`；通过 `--add-dir` 添加的目录中的 `.claude/agents` 与项目的并存 | 相同。托管子代理优先于项目子代理；通过 Codex 的 `--add-dir` 添加的目录（及其其他可写根目录）中的子代理优先级高于用户级、低于项目级；Codex 自身的角色仍然优先 | 完成于 2026-12-01 |
| 正文为空的子代理文件 | 会被接受 | 相同。该代理没有自己的指令 | 完成于 2026-12-01 |
| 子代理的名称 | 名称超过 256 个字符时，较新版本（2.1.292）会拒绝；代理文件的名称中含 `:` 时也会被拒绝，冒号保留给插件命名空间使用（2.1.218） | 相同。这类文件会被跳过，并在日志中给出警告 | 完成于 2026-12-01 |

### 自动记忆

| 功能 | Claude Code | Codex 中的对应实现 | 状态 |
| --- | --- | --- | --- |
| 目录 | `~/.claude/projects/<project>/memory/`，其中 `<project>` 是 Git 仓库主检出目录（或工作目录）的路径，除字母和数字外的每个字符都替换为 `-`；链接工作树的 `.git` 文件只有符合 `git worktree add` 生成的形式时，才会指向主检出目录 | 同一目录，因此一个工具保存的记忆可以由另一个工具召回。该目录在加载会话配置时创建 | 完成于 2026-11-17（`34b9401100`）；工作树检查已于 2026-11-21 完成 |
| 移动记忆目录 | `autoMemoryDirectory`（绝对路径，或以 `~/` 开头）位于 `~/.claude/settings.json` 或项目的 `.claude/settings.local.json` 中，而不是项目共享的 `.claude/settings.json` 中（较新版本在受信任的文件夹中也接受后者）；`CLAUDE_COWORK_MEMORY_PATH_OVERRIDE` 指定目录本身；`CLAUDE_CODE_REMOTE_MEMORY_DIR` 在其路径中代表 `~/.claude` | 相同，与参考源一致 | 完成于 2026-11-17（`34b9401100`） |
| 指令 | 四类记忆，每个记忆对应一个文件，frontmatter 中包含 `name`、`description` 和 `type`，在 `MEMORY.md` 中有一行指向它；还说明哪些内容不应保存、何时读取记忆以及可以在多大程度上信任它；`CLAUDE_COWORK_MEMORY_EXTRA_GUIDELINES` 会被追加 | Claude Code 自己的文本，填入目录路径 | 完成于 2026-11-17（`34b9401100`） |
| 索引 | `MEMORY.md`，截断到 200 行和 25,000 个字符，截断时会有一行警告；在较新版本中，不可见字符以及模仿 Claude Code 自身标记的标签会被中和（2.1.284） | 相同，按字节计数；零宽字符和双向控制字符会被移除，Codex 或 Claude Code 自身包装器所用标签（`</INSTRUCTIONS>`、`<environment_context>`、`<system-reminder>`）中的 `<` 会变成 `&lt;` | 完成于 2026-11-21 |
| 关闭自动记忆 | `CLAUDE_CODE_DISABLE_AUTO_MEMORY` 为 `1` 或 `true`（`0` 或 `false` 会将其开启，无论设置如何）；已设置 `CLAUDE_CODE_SIMPLE`；Web 版 Claude Code 未设置 `CLAUDE_CODE_REMOTE_MEMORY_DIR`；最后一个设置了 `autoMemoryEnabled` 的设置文件将其设为 `false` | 相同。这些变量优先取自设置文件的 `env`，其次取自 Codex 自身环境。关闭时，指令和索引都不会显示，也不会把任何内容设为可写 | 完成于 2026-11-17（`34b9401100`） |
| 重定位后的 Claude Code 配置中的自动记忆 | 使用 `CLAUDE_CONFIG_DIR/projects/<project>/memory`，前提是启动时设置了 `CLAUDE_CONFIG_DIR`。启动时有效的 `CLAUDE_CODE_PROJECT_DIR_NAME` 会提供项目目录名 | 共享自动记忆目录也是如此 | 完成于 2026-11-22。**P0**。 |
| 会话期间权限更改后的记忆目录 | 仍可写 | 相同。在要求允许的情况下，会话期间选择的权限配置（`/permissions`）会像会话启动时的配置一样使其可写 | 完成于 2026-12-01 |

### 插件

| 功能 | Claude Code | Codex 中的对应实现 | 状态 |
| --- | --- | --- | --- |
| 安装了哪些插件 | `~/.claude/plugins/installed_plugins.json`；插件从其记录的第一个安装项的 `installPath` 读取，无论其作用域如何 | 相同 | 完成于 2026-11-18（`471d20cf39`） |
| 启用了哪些插件 | `~/.claude/settings.json`、项目的 `.claude/settings.json` 和 `.claude/settings.local.json` 中的 `enabledPlugins`，按此顺序合并，对于某个 `<plugin>@<marketplace>` ID，后一个文件中的值优先；只有 `true` 才启用 | 相同。已启用但未安装的 ID 会在启动时报告 | 完成于 2026-11-18（`471d20cf39`） |
| 插件提供的内容 | 以 `<plugin>:<skill>` 形式提供的技能、命令、代理、MCP 服务器和钩子 | 相同的组件，由 Codex 的插件加载器从安装路径加载 | 完成于 2026-11-19（`471d20cf39`）、`c58a3409c6`、`3134f1b61a`、`4ff3147125` |
| `${CLAUDE_PLUGIN_ROOT}` | 插件的安装路径，会填入钩子、MCP 和 LSP 声明以及技能、命令和代理的正文中，也会设置到钩子以及 MCP 和 LSP 服务器的环境中（服务器自己的 `env` 优先） | 相同 | 完成于 2026-11-18（`471d20cf39`）、2026-11-21 |
| `${CLAUDE_PLUGIN_DATA}` | 插件的数据目录，在有内容引用它时创建；填入和设置的位置与 `${CLAUDE_PLUGIN_ROOT}` 相同 | 相同，使用 Codex 为该插件保留的目录 `$CODEX_HOME/plugins/data/<plugin>-<marketplace>`（见“不打算做”），其钩子也能看到该目录 | 完成于 2026-11-21 |
| `userConfig`：值的保存位置 | 普通值保存在设置的 `pluginConfigs.<plugin id>.options` 下，标记为 `sensitive` 的值保存在安全存储中 | 普通值来自 `~/.claude/settings.json`，敏感值来自 `~/.claude/.credentials.json` 中的 `pluginSecrets.<plugin id>` | 完成于 2026-11-19（`4ff3147125`） |
| `userConfig`：`${user_config.KEY}` | 会填入 MCP 服务器声明以及技能、命令和代理的正文中（敏感选项只给出名称，不显示值），在参考源中，钩子命令里也会填入（较新版本在钩子的 shell 命令中拒绝使用它，而要求在那里使用 `CLAUDE_PLUGIN_OPTION_<KEY>`） | 在所有这些位置都会填入 | 完成于 2026-11-19（`4ff3147125`）、2026-11-21 |
| `userConfig`：`CLAUDE_PLUGIN_OPTION_<KEY>` | 在插件的钩子环境中，键名转为大写，除字母、数字和 `_` 之外的字符都变为 `_` | 相同 | 完成于 2026-11-19（`4ff3147125`） |
| 清单中的 `agents` 列表 | 代替 `agents/`；它单独指定的 Markdown 文件就是代理 `<plugin>:<name>` | 相同，适用于它列出的目录和文件 | 完成于 2026-11-20（`f987126bd2`）、2026-11-21 |
| 清单中的 `hooks` 和 `mcpServers` | 与先加载的 `hooks/hooks.json` 和 `.mcp.json` 合并：随后按顺序处理每个条目，条目可以是指向另一个文件的路径或内联映射，列表中也可以混用；已经加载的钩子文件不会再次加载，后声明的服务器会替换同名服务器 | 相同；其中的 MCP 捆绑包不会加载（见“留给 jjcn”） | 完成于 2026-11-21 |
| frontmatter 中的 `name` 已经以 `<plugin>:` 开头的插件技能 | 较新版本（2.1.246）不会再次添加前缀，因此 `acme` 插件中的 `name: acme:review` 就是 `/acme:review` | 相同 | 完成于 2026-11-21 |
| 清单中的 `skills` 列表 | 是在 `skills/` 文件夹之外的补充，该文件夹仍会被扫描（较新版本 2.1.136 已不再让它隐藏 `skills/`） | 相同 | 完成于 2026-11-21 |
| 以 UTF-8 字节顺序标记开头的 `plugin.json` | 按没有该标记的方式读取（较新版本 2.1.246 在安装时也如此） | 相同 | 完成于 2026-11-21 |
| 项目的设置及其启用的插件 | 文件夹受信任后才生效 | 在 Codex 信任的项目中生效；在其他位置，它们可以关闭插件，但不能开启插件 | 完成于 2026-11-20（`f987126bd2`） |
| 命令 `PATH` 中的插件 `bin/` | 插件启用期间，其中的文件位于 `Bash` 工具的 `PATH` 中 | 相同。模型运行的命令的 `PATH` 中，Codex 使用的每个 Claude Code 插件的 `bin/` 都排在最前面 | 完成于 2026-12-01 |
| 根目录本身就是其技能的插件：根目录下有 `SKILL.md`，且没有 `skills/`、`"skills": "./"` 或 `"."` | 较新版本（2.1.94、2.1.142、2.1.221）会加载它，并使用其 frontmatter 中的 `name` | 相同 | 完成于 2026-12-01 |

## 留给 jjcn

这些是 Claude Code 的功能，ccn 将其留给 jjcn，因为每一项都需要对 Codex 做深入改动。第三列描述 Codex 中最接近的行为（如果存在的话）。状态列和目标列分别说明 ccn 覆盖的部分以及 jjcn 的目标。

### 指令与规则

| 功能 | Claude Code | Codex 现状及最接近的实现 | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| `/memory` | 列出指令文件和记忆文件并打开它们；开启或关闭自动记忆 | 没有。最接近的是 Codex 的 `/memories`，它针对 Codex 自己的记忆 | **留给 jjcn**。 | **部分目标**。用一条命令列出并打开已加载的指令文件和记忆文件，并切换自动记忆的开关。 |
| `/init` | 为项目写入 `CLAUDE.md` | Codex 的 `/init` 写入 `AGENTS.md` | **留给 jjcn**。 | **完整目标**。让 Claude 风格的 /init 使用项目设置流程写入 CLAUDE.md。 |
| `InstructionsLoaded` 钩子 | 每加载一个指令文件就运行一次 | 不会运行（见“钩子”） | **留给 jjcn**。 | **完整目标**。为每个已加载的指令文件发出 InstructionsLoaded，并带上 Claude 钩子字段。 |

### 技能与斜杠命令

| 功能 | Claude Code | Codex 现状及最接近的实现 | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| Shell 注入（```` ```! ```` 代码块和内联 ``!`command` ``） | 命令会运行，每条命令都要经过 `Bash` 的权限检查，其输出会替换命令本身；被拒绝或执行失败的命令会中止该技能 | 不会运行。Codex 会在轮次开始前把技能放入对话，但此时没有命令会按照会话的沙箱和审批规则运行。文本保持原样，因此模型能看到这些命令，并可以在通常的审批下自行运行它们 | **留给 jjcn**。 | **完整目标**。在调用时通过 Bash 的审批和沙箱路径展开内联命令和围栏代码块中的命令。 |
| 内联运行的技能的 `model` 和 `effort`，frontmatter 中的 `shell`；`disallowed-tools` 和 `background`（较新版本） | `model` 和 `effort` 作用于运行该技能的轮次；技能处于活动状态时，`disallowed-tools` 会移除相应工具（2.1.152）；除非设置为 `background: false`，否则 `context: fork` 技能会在后台运行（2.1.218） | 被忽略。最接近的是技能的 `agents/openai.yaml`，其中保存 Codex 自己的技能设置 | **留给 jjcn**。`disallowed-tools` 已于 2026-12-01 完成。启用 Claude 工具集时，它指定的工具会从下一次请求中移除，直到用户的下一条消息为止；模型调用该技能时也是如此。 | **部分目标**。使用受支持的模型实现内联 model 和 effort 覆盖、shell 选择以及 fork 后台偏好。 |
| 技能 frontmatter 中的 `hooks`，以及其中的 `once` | 在调用技能时注册，并在本次会话的剩余时间内保留；`once` 会在钩子首次成功后将其移除 | 不会运行。最接近的是设置文件中的钩子，它们在整个会话期间运行 | **留给 jjcn**。 | **完整目标**。在调用时注册技能级钩子，并在成功后停用 `once` 钩子。 |
| 终端界面之外的 `/<name> <args>` | 在 `claude -p` 中也可用，适用于用户可调用的技能 | 这是一个 TUI 功能。`codex exec` 和其他客户端用 `$<name>` 附加技能，只有当它们像 TUI 那样把文本连同技能作为结构化技能输入一起发送时，才能得到展开结果 | **留给 jjcn**。 | **部分目标**。作为 Claude CLI 接口的一部分，在非交互式 CLI 输入中展开斜杠技能及其参数。 |
| 技能文本中的 `@<file>` | 调用技能时会附加该文件 | 文本保持原样 | **留给 jjcn**。Claude Code 的文档没有说明文件如何附加（使用哪些路径、技能目录还是工作目录、文件多大），因此无法据此对齐。 | — |
| 压缩前后的技能 | 被调用的技能会被重新放回，每个技能 5,000 个 token | Codex 自己的压缩机制，它不了解技能 | **留给 jjcn**。 | **完整目标**。压缩会话时，按照文档中写明的预算重新插入被调用的技能。 |

### 钩子

| 功能 | Claude Code | 目前的 Codex，以及它最接近的现有功能 | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| Codex 没有的事件：`PermissionDenied`、`Setup`、`TeammateIdle`、`TaskCreated`、`TaskCompleted`、`InstructionsLoaded`、`WorktreeCreate`、`WorktreeRemove`、`FileChanged`，以及较新版本中的事件：`MessageDisplay`（2.1.152）、`DirectoryAdded`（2.1.219）、`PreModelSwitch` 和 `PostModelSwitch`（2.1.251）、`PostToolBatch`（截至 2.1.328） | 运行 | 忽略。Codex 有自己的一些事件，Claude Code 没有（`Interrupt`，以及围绕每次模型请求的两个事件），设置文件无法指定它们。 | **留给 jjcn。** | **部分目标。** 实现缺失的本地生命周期事件，并发出文档中规定的载荷。仅在托管服务中才有的事件取决于对应的服务。 |
| 类型为 `auth_success`、`elicitation_complete`、`elicitation_response` 的 `Notification`，以及较新版本中的 `agent_completed`（2.1.198） | 发送 | 从不发送。最接近的是 Codex 自己在 `config.toml` 中的 `notify` 程序，它在一轮结束时运行。 | **留给 jjcn。** `elicitation_response` 已于 2026-12-01 完成；`agent_completed` 需要 Claude Code 的代理视图，`auth_success` 和 `elicitation_complete` 需要登录流程和 MCP 客户端方面的改动。 | **部分目标。** 覆盖与已支持的登录和 征询流程相关的其余通知。 |
| 提供给 `Stop` 或 `SubagentStop` 的 `prompt` 处理程序的对话内容 | 放在提示词之前 | 只有钩子输入，其中包含 `last_assistant_message`。两种情况下，`agent` 钩子都会读取转录文件。 | **留给 jjcn。** | **完整目标。** 为 Stop 和 SubagentStop 的 prompt 处理程序提供文档中规定的对话上下文。 |
| Claude Code 格式的 `transcript_path` | 每行一条 JSON 消息 | Codex 的 rollout 文件，其中每一行都是 Codex 自己的记录。解析转录文件的钩子因此找不到它要查找的任何消息。最接近的是 `Stop` 输入中的 `last_assistant_message` | **留给 jjcn。** | **完整目标。** 向钩子提供与 Claude 兼容的 JSONL 转录文件。 |
| 写在插件清单而不是钩子文件中、或写在 Codex 自己的 `hooks.json` 中的 `prompt` 和 `agent` 处理程序以及 `if` | 运行（插件清单中的配置） | 不会从这些位置读取 | **留给 jjcn。** 插件清单相关支持已于 2026-12-01 完成；Codex 自己的 `hooks.json` 没有这类处理程序。 | — |
| Codex 拒绝的钩子输出：来自 `PreToolUse` 和 `PermissionRequest` 的 `continue: false` 与 `stopReason`；来自 `PermissionRequest` 的 `updatedInput`、`updatedPermissions` 和 `interrupt`；来自 `PostToolUse` 的 `updatedMCPToolOutput`；来自 `PostToolUse` 的 `updatedToolOutput`，较新版本会对所有工具采用这一输出（2.1.121） | 生效 | 钩子的输出会被报告为无效，并且不产生效果，但随附的阻止或拒绝除外（见“差异”）。最接近的是退出码 2（`PreToolUse`），以及 `deny` 或 `allow` | **留给 jjcn。** | **完整目标。** 通过工具与审批生命周期应用指定的钩子决定和输出更新。 |
| 来自 `SessionStart` 的 `watchPaths` 和 `initialUserMessage`；来自 `SubagentStart` 和 `Notification` 的 `additionalContext`；较新版本中，来自 `SessionStart` 的 `reloadSkills`（2.1.152）和 `sessionTitle`（2.1.152）、来自 `UserPromptSubmit` 的 `sessionTitle`（2.1.94）、来自任意钩子的 `terminalSequence`（2.1.141）、来自 `Stop` 和 `SubagentStop` 的 `additionalContext`（2.1.163），以及 `PreCompact` 钩子通过退出码 2 或 `decision: "block"` 产生的阻止（2.1.105） | 生效 | 忽略 | **留给 jjcn。** 已应用来自 `SubagentStart` 的 `additionalContext`（Codex 会读取它）以及来自 `Stop` 和 `SubagentStop` 的 `additionalContext`（已于 2026-12-01 完成）；Claude Code 的文档没有列出任何来自 `Notification` 的 `additionalContext`。`sessionTitle` 需要为客户端新增一个事件，`PreCompact` 的阻止则需要改动轮次循环。 | **部分目标。** 覆盖可变的会话状态、技能重载和压缩决策。终端控制序列需要单独审查。 |
| `asyncRewake` | 钩子在后台运行，其退出码 2 会唤醒模型 | 忽略。该钩子会作为普通钩子运行。最接近的是 `async` | **留给 jjcn。** | **完整目标。** 当 asyncRewake 命令钩子返回退出码 2 时唤醒会话。 |
| 托管设置中的钩子，以及 `allowManagedHooksOnly` | 无论用户的文件怎么写，托管钩子都会运行；该设置只保留托管钩子 | 不读取 | **留给 jjcn。** | **完整目标。** 应用托管钩子的优先级和 allowManagedHooksOnly。 |
| 子代理 frontmatter 中的钩子；SDK 注册的钩子 | 运行 | 不运行 | **留给 jjcn。** | **完整目标。** 在子代理和 SDK 作用域注册钩子，并将它们与相关生命周期绑定。 |
| 命令处理程序输出的第一行为 `{"async": true}` | 钩子从这一行起转入后台继续运行 | 会被当作钩子的输出读取，并判定为无效。最接近的是在处理程序上使用 `async` | **留给 jjcn。** | **完整目标。** 在处理程序输出文档规定的第一行时，将其切换到后台模式。 |
| `continueOnBlock` | 较新版本（2.1.139）：`args` 会用这些参数启动程序，因此路径无需加引号；`continueOnBlock: true` 会把 `PostToolUse` 钩子阻止的原因告诉 Claude，随后这一轮继续进行 | 不读取。`prompt` 钩子返回阻止时，调用仍会像没有 `continueOnBlock` 时一样结束。 | **留给 jjcn。** Claude Code 默认会在遇到阻止时结束这一轮，这需要改动轮次循环。 | **完整目标。** 支持 argv 和 continueOnBlock，并遵循 Claude 的轮次行为。 |
| 作为 `PreToolUse` 决定的 `"defer"`，以及 `CLAUDE_CODE_DISABLE_DEFERRED_TOOL_RESUME` | 较新版本（截至 2.1.328）：在 `claude -p` 中，这一轮会结束，以便宿主稍后应答该调用并用 `--resume` 恢复；该变量会让恢复过程不执行被延迟的调用 | 不存在。决定为 `allow`、`deny` 或 `ask`。最接近的是 `codex exec resume` | **留给 jjcn。** | **完整目标。** 持久化被延迟的调用，并在非交互式恢复时接受对它们的决定。 |

### Claude 工具集

| 功能 | Claude Code | 目前的 Codex，以及它最接近的现有功能 | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| 除已提供的十二个工具和 `LSP` 之外的工具 | `NotebookEdit`、`TaskCreate`、`TaskGet`、`TaskList`、`TaskUpdate`、`TaskStop`、`SendMessage`、`EnterPlanMode`、`ExitPlanMode`、`EnterWorktree`、`ExitWorktree`、`ToolSearch`、`ListMcpResourcesTool`、`ReadMcpResourceTool`、`CronCreate`、`CronList`、`CronDelete`、`Monitor`、`PowerShell`；供代理团队使用的 `TeamCreate` 和 `TeamDelete`；以及较新版本中的 `EndConversation`（2.1.214）和 `ListAgents`（2.1.224） | 未提供。最接近的有：任务工具用 `update_plan`，后台命令用 `write_stdin`；此外还有 Codex 自己的代理工具（`wait_agent`、`send_input`、`close_agent`，或 v2 的 `send_message`、`followup_task`、`list_agents`）、Codex 的Plan 模式、工具搜索和 MCP 资源工具 | **留给 jjcn。** `NotebookEdit`、`ListMcpResourcesTool` 和 `ReadMcpResourceTool` 已于 2026-12-01 完成（见“与 Claude Code 的差异”）。 | **部分目标。** 提供任务和消息传递工具、工作树和Plan 模式接口以及本地调度。Monitor 和三个 Cron 工具已实现（2026-11-20，`aaa300e67a`）。 |
| `Bash`：后台命令 | 将输出写入结果中指定的输出文件，模型用 `Read` 读取该文件（Claude Code 从 2.1.277 起没有 `TaskOutput`），并可用 `TaskStop` 停止命令；命令结束时模型会收到通知 | 用 `write_stdin` 读取并停止命令；命令结束时模型不会收到通知 | **留给 jjcn。** | **部分目标。** 完成通知已实现（2026-11-19，`6363eace6b`）。目标是实现 Claude 风格的输出句柄，并通过后台任务注册表取消任务。 |
| `Write`：非 UTF-8 文件 | 以 UTF-8 编码覆盖写入 | 无法覆盖，因为 `apply_patch` 接收的是文本 | **留给 jjcn。** | **完整目标。** 通过现有的审批和文件历史路径支持覆盖非 UTF-8 文件。 |
| 较长的结果 | 超过工具限制时会保存到文件中（`Bash` 为 30,000 个字符，`Grep` 为 20,000 个，其他工具最高 50,000 个）；模型会得到文件路径和前 2 KB 内容；较新版本将保存文件的上限设为 1 GB（2.1.265），`bashOutputMaxChars` 和 `taskOutputMaxChars`（最高 128K 个字符，2.1.261）会调整这一限制 | 会像 Codex 历史记录中的任何工具输出一样被截断；超出 Codex 1 MiB 捕获上限的输出，在 `Glob`、`Grep` 或 `WebFetch` 看到之前就会丢失中间部分 | **留给 jjcn。** | **部分目标。** 命令输出的溢出保存已实现（2026-11-20，`f1627b6dc9`）。目标是在截断前保留完整的捕获输出，并为搜索和抓取结果增加溢出保存。 |
| `AskUserQuestion`：`multiSelect` 和选项 `preview` | 可以勾选多个选项；会显示预览 | Codex 的面板每个问题只能选择一个选项，问题会在备注中询问其余选项。不提供预览 | **留给 jjcn。** | **完整目标。** 通过 Claude 的问题 schema 端到端支持多选和预览。 |
| `Agent`：`isolation`、`name`、`team_name`、`mode` 和 `effort`（较新版本，2.1.292） | 接受；较新版本会忽略 `mode`（2.1.212） | 不接受。最接近的是 Codex 的角色和它自己的代理工具 | **留给 jjcn。** `effort` 已于 2026-12-01 完成（`max` 对应 Codex 的 `xhigh`）；`name`、`team_name` 和 `isolation` 属于代理团队和工作树。 | **部分目标。** 通过本地代理生命周期增加工作树隔离和团队角色。 |
| `Agent`：使用 `SendMessage` 继续代理 | 已完成 | Codex 自己的代理工具（`send_input`，或 v2 的 `send_message` 和 `followup_task`） | **留给 jjcn。** | **完整目标。** 通过 SendMessage，按代理的 Claude 标识符恢复已完成的代理。 |
| `Agent`：后台代理结束 | 模型会收到通知并继续运行 | 其结果会被加入对话，但不会因此启动一轮；模型会被告知使用 `wait_agent` 等待结果 | **留给 jjcn。** | **部分目标。** 唤醒空闲的父级代理已实现（2026-11-19，`6363eace6b`）。目标是在完成结果的投递上保持一致，包括后台生命周期的边界情况。 |
| 会话自身代理的工具列表中的 `Agent(type, ...)`（`--agent`） | 限制它可以启动的代理类型 | 没有会话以子代理身份运行，因此不做限制 | **留给 jjcn。** | **完整目标。** 限制使用 `--agent` 启动的会话可以启动的代理类型。 |
| 对过往工具调用的自动审查（Guardian） | 不适用 | 只识别 Codex 的工具名，因此 Claude 工具的调用不会像对应的 Codex 工具那样受到审查 | **留给 jjcn。** | **部分目标。** 通过受支持的审查和工具历史路径提供有用的过往调用审查数据。 |
| `Bash`：命令超时 | 较新版本会将其移到后台 | 命令会被停止，模型会被告知 `Command timed out` | **留给 jjcn。** | **部分目标。** 本地统一执行中，超时后转入后台已实现（2026-11-20，`f1627b6dc9`）。目标是让受支持的执行路径上的超时和任务句柄行为保持一致。 |
| `BASH_DEFAULT_TIMEOUT_MS`、`BASH_MAX_TIMEOUT_MS`、`BASH_MAX_OUTPUT_LENGTH`、`CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS`、`CLAUDE_CODE_GLOB_TIMEOUT_SECONDS`，以及较新版本中的 `bashOutputMaxChars` 和 `taskOutputMaxChars`（2.1.261）、`CLAUDE_CODE_TOOL_MEMORY_LIMIT` 和 `CLAUDE_CODE_WEBFETCH_CACHE_TTL_MS`（2.1.233）、`CLAUDE_CODE_DISABLE_WEB_FETCH`（2.1.285）、`CLAUDE_CODE_WEB_SEARCH_REFILLS_PER_HOUR`（2.1.290），以及其他用于调整工具限制的变量 | 读取 | 不读取。限制是固定的。 | **留给 jjcn。** `BASH_DEFAULT_TIMEOUT_MS`、`BASH_MAX_TIMEOUT_MS`、`BASH_MAX_OUTPUT_LENGTH`（作为 Codex 的 token 预算，四个字符一个 token）和 `CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS` 已于 2026-12-01 完成；它们从设置文件的 `env` 和环境变量读取。 | **部分目标。** 在后台任务和溢出文件上统一应用共享的输出上限。 |
| `WebFetch`：`offset`，用于在长页面中继续阅读（较新版本） | 接受 | 没有此参数 | **留给 jjcn。** Claude Code 的文档列出了这个参数，却没有说明页面如何切分来配合它。 | — |
| `Agent`：结果如何到达模型 | 较新版本（2.1.277）会把结果放在一个标明其为子代理输出的标题下，并缩进呈现，使其文本不会被误认为是会话自身的指令 | 代理的最终消息，不带标题 | **留给 jjcn。** | **完整目标。** 在 Claude 的工具响应和通知生命周期中投递前台与后台代理的结果。 |
| `Bash`：命令所改文件的差异（`bashEditDiffEnabled`） | 较新版本（2.1.269）会将其加入结果 | 不读取。结果中只有命令的输出。最接近的是 Codex 界面中这一轮的差异 | **留给 jjcn。** | **部分目标。** 将命令引起的编辑与该命令关联起来，用于渲染和符合条件的检查点。 |
| Code 模式（`CLAUDE_CODE_EXPERIMENTAL_CODE_MODE=1`） | 较新版本（2.1.323，实验性功能）：模型在一个 `REPL` 工具中编写 JavaScript，在一步内调用其他工具，每次调用都受各自的规则和 `PreToolUse` 钩子约束 | 不存在。最接近的是 Codex 自己的 code 模式（功能 `code_mode`），它调用的是 Codex 的工具 | **留给 jjcn。** | **部分目标。** 提供等价的、不依赖提供商的代码工具接口和兼容性标志。 |
| 会话之间的消息：`SendMessage` 可发往本机或账号中的另一会话，此外还有 `ListAgents`、提示词中的 `@<name>`、`crossSessionInbound`、`dialogExpiry` | 较新版本（2.1.224）：会话之间可以互相发送消息；运行时不会出现权限提示的会话会把收到的消息暂存起来等待批准 | 不存在。最接近的是 v2 的 `send_message` 和 `list_agents`，它们只能联系同一个会话中的代理 | **留给 jjcn。** | **部分目标。** 支持本地会话发现和消息传递。账号范围内的消息传递取决于提供商。 |

### 权限规则与设置

| 功能 | Claude Code | Codex 目前的情况，以及最接近的现有能力 | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| 托管设置（`/etc/claude-code/managed-settings.json` 和 `managed-settings.d/`，即系统的设备管理），其优先级高于其他所有文件；`allowManagedPermissionRulesOnly`、`strictPluginOnlyCustomization`、较新版本中的键（`claudeMd`、`policyHelper`、`managedSourcesBehavior`、`enforceAvailableModels`、`requiredMinimumVersion`、`requiredMaximumVersion`、`pluginSuggestionMarketplaces`、`prependPlugins`、`appendPlugins`、`allowManagedModsOnly`），以及其他只能由托管设置设定的键 | 已应用 | 不读取。最接近的是 Codex 自身的 requirements 和托管配置 | **留给 jjcn。** | **部分目标。** 使用 jjcn 的设置加载器，为受支持的键实现本地托管设置及其优先级。 |
| 关闭 Claude 工具集时，`Bash` 之外工具的 `permissions` | 已应用 | 未应用：只有用户文件中的命令前缀规则会成为 Codex 命令规则。其余规则需要开启 Claude 工具集后才会应用 | **留给 jjcn。** | **部分目标。** 通过 jjcn 的权限层，为等效的原生工具提供工具策略。 |
| 命令行给出的规则和设置（`--allowedTools`、`--disallowedTools`、`--settings`、`--setting-sources`） | 已应用 | 没有这些选项。最接近的是用于 Codex 自身设置的 `-c key=value` 和 `--profile` | **留给 jjcn。** | **完整目标。** 按照文档所述的优先级，加载 Claude CLI 的设置并选择来源。 |
| 对一次调用的“不再询问” | 将允许规则写入 `.claude/settings.local.json` | Codex 自身的“在会话内批准”；不会向 Claude Code 的文件写入任何内容 | **留给 jjcn。** | **完整目标。** 将批准提示中获准的 Claude 模式持久化。 |
| `permissions.blockWritesOutsideWorkingDirectories`、`permissions.blockReadsOutsideWorkingDirectories` | 较新版本：在所有模式下，`Write`、`Edit` 和 `NotebookEdit` 都会拒绝工作目录之外的路径（2.1.314）；读取这些路径的命令会请求批准，在 bypass 和 auto 模式下也是如此（2.1.257、2.1.327） | 不读取。最接近的是用于写入的 `workspace-write` 沙箱 | **留给 jjcn。** | **部分目标。** 通过权限层和沙箱层，对受支持的工具施加目录限制。 |
| `--restricted` 和 `CLAUDE_CODE_RESTRICTED=1` | 较新版本（2.1.248）：运行命令或代码的工具以及 `WebFetch` 会被移除，文件工具只能在工作目录内使用，用户和项目的设置文件会被忽略 | 没有此选项。最接近的是 `read-only` 沙箱和 `codex exec --ignore-user-config` | **留给 jjcn。** | **部分目标。** 为受支持的 jjcn 能力和配置来源提供受限模式。 |

### 子代理

| 功能 | Claude Code | Codex 目前的情况，以及最接近的现有能力 | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| frontmatter 中除 `name`、`description`、`effort`、`maxTurns`、`skills`、`mcpServers`、`tools` 和 `disallowedTools` 之外的字段：`hooks`、`initialPrompt`、`memory`、`background`、`isolation`、`color`，以及较新版本中的 `omitClaudeMd`（2.1.271）和 `autoCompactWindow`（2.1.296） | 已使用 | 未使用。最接近的是 Codex 角色自身的配置文件 | **留给 jjcn。** `autoCompactWindow` 已于 2026-12-01 完成（见“与 Claude Code 的差异”）；`omitClaudeMd` 需要子会话在不带 Claude Code 文件的情况下获取指令，而同一个提供商会将用户的文件和 Codex 自身的文件一起提供给每个会话；`initialPrompt` 仅适用于 `--agent`。 | **部分目标。** 在代理生命周期中实现记忆、钩子生命周期、后台代理和隔离。保留各提供商特有的上下文限制。 |
| 关闭 Claude 工具集时的 `tools` 和 `disallowedTools` | 已应用 | 被忽略：这些名称属于 Claude Code，而只有 Claude 工具集才会提供这些工具 | **留给 jjcn。** | **部分目标。** 通过 jjcn 的工具注册表，对等效的原生工具强制实施映射后的允许列表和拒绝列表。 |
| `tools` 下由服务端运行的工具，以及代码模式和工具搜索添加的工具 | 不适用 | 未过滤 | **留给 jjcn。** | **部分目标。** 如果提供商将这些工具作为可选择的函数暴露，就对通过代码模式和搜索呈现的工具应用过滤。 |
| 子代理自身的记忆（`memory: user`、`project` 或 `local`） | 拥有自己的目录（`~/.claude/agent-memory/<name>/` 等），并展示给该子代理 | 不保留 | **留给 jjcn。** | **完整目标。** 为每个代理提供其配置的用户、项目或本地记忆目录。 |
| 通过 `--agents` 指定的子代理 | 已加载 | 没有此选项 | **留给 jjcn。** 托管子代理和已添加目录中的子代理已于 2026-12-01 完成（见“完全兼容”）。 | **完整目标。** 添加 CLI 定义的代理，并在所有来源都存在时遵循其作用域和优先级。 |
| 以子代理身份运行的会话（`--agent`、`agent` 设置） | 整个会话采用该子代理的提示词、工具和模型 | 没有此选项。最接近的是 Codex 的 profile | **留给 jjcn。** | **完整目标。** 根据 `--agent` 或设置，以选定的 Claude 代理角色启动根会话。 |
| 代理团队（`TeamCreate`、队友、`team_name`） | 一项实验性功能；较新版本（2.1.178）为每个会话提供一个团队，不再提供 `TeamCreate` 和 `TeamDelete`，并通过 `Agent` 工具的 `name` 启动队友 | 没有此功能。最接近的是 Codex 自身的多代理工具 | **留给 jjcn。** | **部分目标。** 支持本地队友、按名称路由和团队生命周期。账户范围的协调需要服务支持。 |
| 分叉的子代理（`CLAUDE_CODE_FORK_SUBAGENT`） | 较新版本（2.1.117、2.1.121）：子代理从父级对话的副本开始；设为 `0` 会将其关闭（2.1.328） | 没有此功能。最接近的是 Codex 的 `/fork`，它分叉的是会话，而不是子代理 | **留给 jjcn。** | **完整目标。** 按照已配置的 Claude 分叉行为来分叉代理上下文。 |

### MCP 服务器

| 功能 | Claude Code | Codex 目前的情况，以及最接近的现有能力 | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| `sse` 和 `ws` 服务器 | 会启动（`sse` 在 Claude Code 中已弃用） | Codex 只支持 stdio 和 streamable HTTP。对于 `sse` 服务器，Codex 会在其 `url` 上通过 streamable HTTP 尝试连接，并在日志中给出警告，因此在该地址也能响应 streamable HTTP 的服务器可以正常工作，而只支持旧版 SSE 传输的服务器会启动失败；`ws` 服务器则会启动失败 | **留给 jjcn。** | **部分目标。** 为仍有需要的本地服务器添加旧版 SSE 支持。单独评估 WebSocket 传输。 |
| 插件的 MCP bundle（`.mcpb`） | 已使用 | 不加载；插件本身仍会被使用 | **留给 jjcn。** | **完整目标。** 通过插件包和配置生命周期处理 bundle。 |
| `managed-mcp.json`、`allowedMcpServers`、`deniedMcpServers`、`managedMcpServers`（较新版本，2.1.259） | 决定哪些服务器可以运行 | 不读取 | **留给 jjcn。** | **部分目标。** 加载托管的 MCP 配置，并对受支持的传输应用策略。 |
| `--mcp-config`、`--strict-mcp-config` | 为单次运行提供的服务器 | 没有这些选项。最接近的是 `-c mcp_servers.<name>...` | **留给 jjcn。** | **完整目标。** 采用 Claude CLI 的来源顺序，并实现严格隔离。 |
| `MAX_MCP_OUTPUT_TOKENS`，以及较新版本中的 `CLAUDE_CODE_MCP_STARTUP_WAIT_MS`（2.1.274）和 `CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH`（2.1.280） | 会读取 | 设置 `CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH` 后，Codex 会把每个 MCP 工具描述和服务器指令截断到该字符数（Codex 默认不截断，因此不会应用 Claude Code 的默认值 4,096 和 16,384）；另外两个不会被读取。最接近的是 `config.toml` 中服务器的 `startup_timeout_sec` 和 `tool_timeout_sec` | **留给 jjcn。** `CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH` 已于 2026-12-01 完成。`CLAUDE_CODE_MCP_STARTUP_WAIT_MS` 设置的是无人参与的会话在第一轮的等待时间，而 Codex 没有这种会话级等待（每个服务器都有自己的 `startup_timeout_sec`）；`MAX_MCP_OUTPUT_TOKENS` 需要对 MCP 输出施加限制，而 Codex 没有这样的限制。 | **完整目标。** 在 MCP 注册表边界实现启动、输出和描述限制。 |
| 服务器的提示词以 `/mcp__<server>__<prompt>` 提供，资源以 `@<server>:<uri>` 提供 | 已提供 | 取决于 Codex 自身的 MCP 客户端提供哪些内容；不会添加这些形式 | **留给 jjcn。** | **完整目标。** 通过 Claude 的命令与提及接口暴露服务器提示词和资源引用。 |
| 后台 MCP 调用：任务、超过 2 分钟的调用、`CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS`、`CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND` | 较新版本会将长时间调用（2.1.212）或服务器的任务（2.1.319）移到后台，并在其结束后将结果告知模型 | Codex 会等待该调用，最长到 `tool_timeout_sec` | **留给 jjcn。** | **完整目标。** 处理由任务支撑的 MCP 调用和自动转入后台的 MCP 调用，并支持完成与取消。 |
| 较新协议版本中的 URL 征询，以及 `bareElicitationCapability` | 较新版本（2.1.281、2.1.287）：服务器可以要求进行浏览器流程，调用会等待该流程完成 | Codex 自身的 MCP 客户端会以自己的方式应答 elicitation；不会读取该键 | **留给 jjcn。** | **部分目标。** 为有可用客户端的会话支持 URL 征询 和能力协商。 |
| `/mcp reconnect all`、为获取更宽的 OAuth 权限范围而重新登录、`claude mcp login` 和 `logout`、`claude mcp add-json <name> -` | 较新版本（2.1.186 至 2.1.327） | Claude Code 的服务器没有这些功能。最接近的是 Codex 自身的 `codex mcp login`、`logout` 和 `add` | **留给 jjcn。** | **部分目标。** 通过 jjcn 的注册表和 CLI，为兼容的 MCP 服务器支持重连、登录、登出和权限范围续期。 |
| 提供给服务器的内容：会话新增的目录（作为 `roots/list`），以及 stdio 服务器环境中的 `CLAUDE_CODE_SESSION_ID`、`CLAUDECODE=1` 和 `CLAUDE_PROJECT_DIR` | 较新版本（2.1.139 至 2.1.203） | 不提供：roots 属于 Codex 自身，而这些变量只为钩子设置 | **留给 jjcn。** 对于 `~/.claude.json` 和 `.mcp.json` 中的 stdio 服务器，`CLAUDECODE=1` 和 `CLAUDE_PROJECT_DIR` 已于 2026-12-01 完成，除非服务器自身的 `env` 设置了它们；插件的服务器尚未获得这些变量；`CLAUDE_CODE_SESSION_ID` 需要会话，而服务器的配置会在会话之前读取；`roots/list` 需要协议支持。 | **完整目标。** 通过协议暴露已配置的 roots，并使 stdio 环境保持一致。 |
| `alwaysLoad`、`_meta["anthropic/maxResultSizeChars"]`、保留名称 `workspace` | 较新版本：服务器的工具不会进入工具搜索的延迟加载（2.1.121）；工具结果最多 500K 字符时会完整传递（2.1.91）；名为 `workspace` 的服务器会被跳过（2.1.128） | 不读取；没有保留名称 | **留给 jjcn。** 保留名称 `workspace` 已于 2026-12-01 完成（该服务器会被跳过，同时日志中会给出警告）；`alwaysLoad` 需要按服务器单独配置的设置，而 Codex 的 MCP 配置和工具暴露机制都缺少这一设置。 | **完整目标。** 在 MCP 注册表中实现 `alwaysLoad`，以及文档所述的命名和输出行为。 |

### 自动记忆

| 功能 | Claude Code | Codex 目前的情况，以及最接近的现有能力 | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| 在一轮结束时后台提取记忆 | 在某些构建中提供，由开关控制 | 未实现：只有模型在一轮对话中写入记忆时，记忆才会被保存。最接近的是 Codex 自身的记忆功能，其文件保存在其他位置 | **留给 jjcn。** | **部分目标。** 在符合条件的轮次结束后，使用受支持的模型和常规写入策略提取本地项目记忆。 |
| 团队记忆、助手模式的每日日志，以及某些构建会添加到指令中的过往对话记录搜索 | 某些构建中提供 | 无 | **留给 jjcn。** | **部分目标。** 覆盖本地团队记忆、每日日志和对话记录查找。由服务端托管的团队存储不在范围内。 |

### 插件

| 功能 | Claude Code | Codex 当前情况与最接近的能力 | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| 已安装或已启用的插件发生变更 | 重新加载插件后即可显示 | 在下一个会话开始时显示 | **留给 jjcn。** | **完整目标。** 在会话期间通过插件生命周期重新加载已安装和已启用的插件。 |
| 从未设置过的 `userConfig` 选项的取值 | 在安装、启用或配置插件时，在 `/plugin` 中询问；如果用户不提供任何值，则使用清单中的 `default`；未标记为 `required` 的选项留空时读作空值（2.1.119） | 无法询问。会使用清单中的 `default`，未标记为 `required` 的选项读作空值（已于 2026-11-21 完成）。如果钩子的命令引用了必填选项却没有提供值，该钩子会被跳过并给出警告；如果 MCP 服务器中的字符串引用了该选项，则保持原样，并在日志中给出警告。请在 Claude Code 中设置该选项 | **留给 jjcn。** | **完整目标。** 提供配置提示，并将所选值存储到插件配置层中。 |
| macOS 上标记为 `sensitive` 的 `userConfig` 值 | 从钥匙串读取 | 不读取。敏感选项在 Codex 中没有值。在其他系统上，这些值从 `~/.claude/.credentials.json` 读取 | **留给 jjcn。** | **部分目标。** 在受支持的平台上使用平台凭据存储，并保留平台安全的回退方案。 |
| 没有 `plugin.json`、以市场条目作为清单的插件；向 `plugin.json` 添加组件的市场条目 | 加载 | 不读取。只读取安装路径下的 `plugin.json` | **留给 jjcn。** 需要由 Codex 的插件加载器读取市场文件并将其合并到清单中。 | **完整目标。** 解析仅含条目的清单，并合并其文档中列出的组件。 |
| 托管 `enabledPlugins`（其中的 `false` 会阻止用户启用插件）、来自 `--add-dir` 和 `--plugin-dir` 的插件，以及 Claude Code 的内置插件 | 生效 | 不读取。托管设置阻止的插件仍会被使用 | **留给 jjcn。** | **部分目标。** 应用托管插件的优先级和目录来源。为随附插件复用等价的本地默认值。 |
| 插件的 `settings.json` | 保留其中的 `agent` 键，使会话以该代理身份运行；较新版本（2.1.323）已弃用该键并给出警告 | 不加载。会话不能以子代理身份运行（见“子代理”） | **留给 jjcn。** | **完整目标。** 通过 jjcn 设置层，按文档说明的优先级加载插件设置。 |
| 插件的 `dependencies` | 如果插件的依赖缺失，则不加载该插件；较新版本还会从已添加的市场安装缺失的依赖（2.1.116），将其与插件一并启用，拒绝禁用一个被其他插件需要的插件（2.1.143），并使用 `claude plugin prune` 移除孤立项（2.1.121） | 不检查 | **留给 jjcn。** | **完整目标。** 在安装和激活期间解析并校验插件依赖。 |
| 市场策略（`strictKnownMarketplaces`、`blockedMarketplaces`；较新版本中的所有者通配符 `"owner/*"`，2.1.223，以及名称 `additionalMarketplaces` 和 `allowedMarketplaces`，2.1.232） | 来自不允许市场的插件不会加载 | 不读取 | **留给 jjcn。** | **部分目标。** 对 jjcn 支持的市场来源执行策略。 |
| Mods（较新版本，2.1.287 至 2.1.330）：插件中的 JavaScript 或 TypeScript 模块，以及内置 mod，例如 chart mod easel | 在 Claude Code 内部通过 `$` 接口运行的代码，可以介入提示词、轮次、工具调用（`tool.check`）、代理和请求，注册工具和命令，并绘制窗格和条带；托管设置可以只允许托管 mod（`allowManagedModsOnly`） | 不加载，也不给出提示；插件的其余部分仍会使用。介入提示词和工具调用的部分可以映射到本 fork 的钩子；该接口没有对应实现 | **留给 jjcn。** | **部分目标。** 在显式的执行边界下评估本地 JavaScript 或 TypeScript mod。覆盖受支持的 mod API 和兼容的内置 mod。 |
| 较新版本的市场来源：`archive`（通过 HTTPS 获取的 zip，2.1.224）、`command`（2.1.229）、`headersHelper`（2.1.238）、GitLab（2.1.232）、`skipLfs`（2.1.153）；`defaultEnabled: false`（2.1.154）；`.claude/skills` 文件夹中的插件（2.1.157）；通过 `--plugin-dir` 指定的插件文件夹（2.1.265） | 从这些来源安装并加载插件 | 不读取。只使用 Claude Code 安装的插件 | **留给 jjcn。** | **部分目标。** 添加受支持的 HTTPS archive 和 Git 来源、市场默认值以及插件目录发现。单独审查基于命令的来源。 |
| 插件的监控器、工作流和主题（较新版本） | 使用 | 不加载 | **留给 jjcn。** | **部分目标。** 通过相应的本地子系统加载插件的监控器、工作流和主题。 |

### 本 fork 读取的文件之外的功能

Claude Code 有些功能并不在本 fork 读取的配置范围内。Codex 往往有对应的自有功能，配置方式也自成一套。

| 功能 | Claude Code | Codex 目前的情况及最接近的功能 | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| 输出样式（`outputStyle`、`~/.claude/output-styles/`） | 替换系统提示词的部分内容；较新版本新增内置样式 `Concise`（2.1.237） | 不读取。最接近的是 `config.toml` 中的 `personality`、`developer_instructions` 和 `model_instructions_file` | **留给 jjcn。** | **完整目标。** 加载内置和用户定义的输出样式，并将其应用到会话提示词。 |
| `alwaysThinkingEnabled`、`MAX_THINKING_TOKENS`、`CLAUDE_CODE_DISABLE_ULTRATHINK`（较新版本，2.1.316） | 设置模型思考的多少 | 不读取。最接近的是由 `effortLevel` 设置的 `model_reasoning_effort`（参见“与 Claude Code 的差异”） | **留给 jjcn。** Codex 的模型采用推理强度，没有单独的思考开关。关闭思考后只能使用模型支持的最低强度，而读取配置时无从得知该最低强度是多少；模型不支持的强度会被拒绝或替换。`CLAUDE_CODE_DISABLE_ULTRATHINK` 无需额外处理，因为本 fork 从不为 `ultrathink` 提高推理强度。 | **部分目标。** 应用提供商提供的兼容推理强度控制与模型专属上限。 |
| `~/.claude/keybindings.json`、`editorMode`，以及较新版本中的 `keybindingFlavor`（2.1.238）、vim 的可视模式（2.1.118），还有操作 `selection:clear`（2.1.234）和 `effortSlider:*`（2.1.284） | 键位绑定与 vim 模式 | 不读取。最接近的是 `[tui.keymap]`，以及 Codex 的 `/keymap` 和 `/vim` | **留给 jjcn。** | **部分目标。** 导入兼容的键位绑定和编辑器模式，然后按 TUI 支持的范围实现缺失的本地编辑操作。 |
| 会话：`~/.claude/projects/` 下的会话记录、`--continue`、`--resume`、`--fork-session`、`cleanupPeriodDays`，以及较新版本中的 `claude purge`（2.1.126 中为 `claude project purge`，2.1.288 中更名）和 `CLAUDE_CODE_PROJECT_DIR_NAME`（2.1.234） | 保留、恢复和清理 | Codex 会继续并恢复自己的会话。当启动器设置 `CLAUDE_CONFIG_DIR` 时，`CLAUDE_CODE_PROJECT_DIR_NAME` 已经用于选择共享的自动记忆目录 | **留给 jjcn。** | **部分目标。** 读取并导入包含受支持事件类型的本地会话记录，然后为这些会话提供恢复、分叉和保留功能。 |
| 检查点与 `/rewind` | 将文件和对话恢复到更早的提示词；较新版本还能回退到执行 `/clear` 之前（2.1.191） | Codex 只能在对话中回退 | **留给 jjcn。** | **部分目标。** 本地文本编辑检查点和恢复功能已经实现（2026-11-20，`39f6a93cc3`）。目标是为受支持的检查点提供 /rewind 命令和跨 clear 的恢复。 |
| `/compact <instructions>`、自动压缩设置，以及较新版本中的空闲压缩（`idleCompaction`、`CLAUDE_CODE_IDLE_COMPACT_MIN_TOKENS`，2.1.299）和 `/autocompact`（2.1.288） | 可按请求带重点压缩，也会自动压缩 | Codex 自己的 `/compact` 和 `model_auto_compact_token_limit` | **留给 jjcn。** | **部分目标。** 通过可用的提供商路径，支持自定义压缩指令和本地空闲压缩设置。 |
| Codex 没有对应命令的内置命令（`/security-review`、`/context`、`/cost`、`/add-dir`、`/doctor` 等；较新版本中还有 `/code-review`、`/cd`、`/reload-skills`、`/subtask`、`/checkup`、`/skill-doctor`、`/doctor prompt-audit`、`/team-onboarding`、`/powerup`、`/scroll-speed`、`/focus`、`/usage`、`/list-agents`） | 已有 | Codex 自己的命令（`/review`、`/status`、`/diff` 等）；缺少的命令可以写成技能 | **留给 jjcn。** | **部分目标。** 在 jjcn 具备相应底层能力的地方，添加等效的本地命令，包括 /reload-skills 和诊断命令。 |
| 工作树（`--worktree`、`.worktreeinclude`、`worktree.*`，较新版本中还有 `worktree.baseRef`，2.1.133） | 会话位于独立的工作树中 | 不读取。最接近的是 Codex 的 `/worktree` | **留给 jjcn。** | **完整目标。** 通过 jjcn 的工作树生命周期，支持工作树的 CLI 选择、baseRef 和包含文件。 |
| `claude -p` 及其选项（`--output-format`、`--input-format`、`--json-schema`、`--max-turns`、`--system-prompt`、`--append-system-prompt`；较新版本中还有 `--exclude-dynamic-system-prompt-sections`（2.1.98）、`--forward-subagent-text`（2.1.212）、`--append-subagent-system-prompt-file`（2.1.261）、`--system-prompt-snapshot`（2.1.267）） | 无人参与、由这些选项控制的运行 | `codex exec`，支持 `--json`（Codex 自有格式的事件）和 `--output-schema`；其他选项没有对应项 | **留给 jjcn。** | **部分目标。** 通过 jjcn 自身的 CLI 提供兼容的打印模式命令，以及受支持的 JSON、流式与输入选项。 |
| 定时提示词与监视器（`CronCreate`、`Monitor`、`/loop`；较新版本中还有 `CLAUDE_CODE_LOOP_KEEPALIVE`，2.1.319） | 模型自行安排提示词，并监视某条命令；较新版本可让周期性任务持续最长 30 天（2.1.330） | 没有 | **留给 jjcn。** | **部分目标。** 监视器和会话 Cron 工具已经实现（2026-11-20，`aaa300e67a`）。目标是为受支持的传输方式提供 /loop 和持久化的本地调度，并记录相应限制。 |
| 通道 | 向会话推送事件 | 没有 | **留给 jjcn。** | **部分目标。** 将本地通道投递与基于账号的通道分开评估。 |
| `respectGitignore`、`fileSuggestion`、`defaultShell`、`plansDirectory`、`CLAUDE_CODE_DISABLE_FILE_MENTIONS`（较新版本，2.1.299） | 调整文件补全、shell 和计划存放位置 | 不读取 | **留给 jjcn。** | **部分目标。** 在 CLI 中支持兼容的文件建议、shell 选择和路径自定义。 |
| 工作流：`Workflow` 工具、`/workflows`、`.claude/workflows`、`disableWorkflows`、`workflowSizeGuideline`、`ultracode` 关键字、`CLAUDE_CODE_WORKFLOW_MAX_CONCURRENT_AGENTS` | 较新版本（2.1.154 至 2.1.285；参考源码通过构建开关保留了一种早期形式）中，Claude 编写的脚本可在后台运行数十到数百个子代理 | 没有。最接近的是 Codex 的多代理工具和 `codex exec` | **留给 jjcn。** | **部分目标。** 在受支持的环境中运行本地工作流脚本，配备有界的子代理调度器和工作流命令。 |
| 后台会话与代理视图：`claude --bg`、`/bg`、`claude agents`、`claude attach`、`claude logs`、`/stop`、`worktree.bgIsolation` | 较新版本（2.1.139 至 2.1.290；参考源码通过构建开关保留了一种早期形式）中，会话以分离方式运行，集中列在一个视图中，可在其中回复并接入会话 | 没有。最接近的是 `codex resume`、Codex 的 `/fork`、`/ps` 和 `/stop` | **留给 jjcn。** | **部分目标。** 通过 jjcn 自身的守护进程和会话界面，实现分离运行的本地会话，以及接入、日志和停止功能。 |
| 立即发送（`ctrl+enter`） | 较新版本（2.1.275）会让排队中的消息立即发出，并中断当前轮次；正在运行的工具转入后台，而不是停止 | 未提供。最接近的是 Codex 的队列，按 Esc 中断 | **留给 jjcn。** | **完整目标。** 立即发送排队中的消息，同时保留文档所述的后台工具行为。 |
| `--safe-mode`、`CLAUDE_CODE_SAFE_MODE` | 较新版本（2.1.169）可在启动时关闭 `CLAUDE.md`、插件、技能、钩子和 MCP 服务器 | 没有这样的选项。最接近的是 `CCN_CLAUDE_COMPAT=0`，它会排除 Claude Code 的全部配置 | **留给 jjcn。** `CCN_CLAUDE_COMPAT=0` 还会排除 Claude Code 设置中的权限规则，而安全模式会保留这些规则；这五类来源各自需要一个独立开关。 | **完整目标。** 在安全模式启动期间禁用文档中记录的配置来源和扩展来源。 |
| OpenTelemetry（`CLAUDE_CODE_ENABLE_TELEMETRY`、`OTEL_*` 变量），以及较新版本新增的内容（`OTEL_LOG_RAW_API_BODIES`、`OTEL_LOG_ASSISTANT_RESPONSES`、`OTEL_METRICS_INCLUDE_REPOSITORY`、`OTEL_RESOURCE_INCLUDE_HOST`、`TRACEPARENT`、新事件与属性；2.1.98 至 2.1.326） | 导出 Claude Code 的指标、事件和追踪 | 不读取。最接近的是 `config.toml` 中的 `[otel]`，以及 Codex 自己的事件 | **留给 jjcn。** | **部分目标。** 为受支持的遥测事件提供兼容的指标与追踪配置。 |
| 模型请求的重试与流式传输：`CLAUDE_CODE_MAX_RETRIES`、`CLAUDE_CODE_RETRY_WATCHDOG` 及其变量、`CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS` 和 `MAX_DELAY_MS`、`CLAUDE_CODE_NONSTREAMING_TIMEOUT_RETRIES`、`CLAUDE_ENABLE_STREAM_WATCHDOG`、`CLAUDE_CODE_GZIP_REQUEST_BODIES` | 较新版本（2.1.186 至 2.1.312）支持无人值守的重试，可等待过载和用量限制结束，并支持退避 | 不读取。最接近的是 `config.toml` 中模型提供商的 `request_max_retries`、`stream_max_retries` 和 `stream_idle_timeout_ms` | **留给 jjcn。** | **部分目标。** 将兼容的重试与流式控制映射到支持它们的提供商。 |
| 较新版本中用于调整 Claude Code 自身运行的变量：用于子进程的 `AI_AGENT`（2.1.120）、`CLAUDE_CODE_PERFORCE_MODE`（2.1.98）、`CLAUDE_CODE_SUBPROCESS_ENV_SCRUB`（2.1.98）、`CLAUDE_CODE_SCRIPT_CAPS`（2.1.98）、`CLAUDE_CODE_SIMPLE_SYSTEM_PROMPT`（2.1.330）、`CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS`（2.1.328）、`CLAUDE_CODE_DISABLE_AGENT_PROGRESS_SUMMARIES` 和 `CLAUDE_CODE_RESUME_HINT_COMMAND`（2.1.323） | 读取 | 不读取 | **留给 jjcn。** | **部分目标。** 随着相应本地功能落地，逐个支持这些变量。将服务专属变量和模型专属变量限制在受支持的提供商范围内。 |

## 不打算做

ccn 不会做的事如下。jjcn 一列给出 jjcn 的目标。

### 与 Codex 核心绑定

以下差异与 Codex 的模型、沙箱、审批路径、项目信任以及由提供商运行的工具绑定。第三列和第四列说明制约因素以及 ccn 提供的行为。状态列和目标列则展示部分适配器或更深入的 jjcn 改动所覆盖的范围。

| 功能 | Claude Code | 制约因素 | Codex 的替代做法 | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- | --- |
| Claude 模型：`prompt` 或 `agent` 钩子的 `model`，子代理或技能的 `model`，`Agent` 工具的 `model`（`sonnet`、`opus`、`haiku`），`inherit`，`model`、`availableModels` 和 `fallbackModel` 设置，`opusplan`、`[1m]`、`CLAUDE_CODE_SUBAGENT_MODEL`，以及较新版本中的 `CLAUDE_CODE_SUBAGENT_MODEL_FORCE`、`CLAUDE_CODE_WORKFLOW_SUBAGENT_MODEL`、`deniedModels`、`availableModelsMatch`、`enforceAvailableModels` 和 `ANTHROPIC_*` 变量 | 指定的模型会运行 | Codex 运行其自有提供商的模型，而不是 Claude 的模型 | 钩子的模型由 `ccn-config.toml` 中的 `[hooks.models]` 映射，否则忽略。开启 Claude 工具集后，子代理的 `model` 也按同样方式映射，否则不设置（`inherit` 也是如此），让该代理在父代理的模型上运行；`Agent` 工具的 `model` 优先处理，同样按这种方式映射，否则就视为 Codex 已知的模型名称。技能的 `model` 不设置，但 `context: fork` 的技能除外，它的模型会像子代理一样由 `[hooks.models]` 映射；这些设置不会被读取 | **保持现有覆盖。** 为受支持的钩子和代理保留具名模型映射。 | **部分目标。** 在受支持的提供商和代理作用域中扩展别名与覆盖。Claude 模型的执行依赖已配置的提供商。 |
| 权限模式：`defaultMode`、`--permission-mode`，以及钩子输入中的 `permission_mode`（`default`、`acceptEdits`、`plan`、`auto`、`dontAsk`、`bypassPermissions`）；`disableBypassPermissionsMode`；子代理的 `permissionMode`；较新版本在未设置权限模式时以auto 模式启动交互式会话（2.1.283），并新增 `CLAUDE_CODE_AUTO_MODE_SERVER`（2.1.281）和 `CLAUDE_CODE_DISABLE_DANGEROUS_RM_TIMEOUT`（2.1.281） | 一个模式决定哪些操作需要询问 | Claude Code 只有一个设置，Codex 则分为审批策略和沙箱模式两个设置，而 Claude Code 的任何模式都不等于这两者的某种组合 | `defaultMode` 不会生效。子代理的 `permissionMode: dontAsk`（不包括插件的设置）会以审批策略 `never` 启动该代理，因此原本会询问的操作会被拒绝；它的其他模式都沿用父级的策略。其中，`default` 与 Claude Code 相同；`bypassPermissions` 只在父级也绕过审批时才成立；`acceptEdits`、`plan` 和 `auto` 则因为没有对应项，也沿用父级策略（2026-11-21 完成）。传给钩子的模式是 `default`；如果 Codex 从不询问，则是 `bypassPermissions` | **保持现有覆盖。** 保留现有的审批与沙箱模式，以及受支持的子代理映射。 | **部分目标。** 在 jjcn 的审批与沙箱实现之上，实现与 Claude 兼容的模式选择和切换。 |
| `allow` 规则或 `dangerouslyDisableSandbox` 具有最终决定权 | 调用会执行；如果请求脱离沙箱，就在沙箱外执行 | 沙箱不属于审批的一部分，能否脱离沙箱由 Codex 的编排器决定，模型可写的文件中的规则不能对此作出决定 | 被允许的调用无需询问即可运行，但仍处于沙箱内。脱离沙箱要经过 Codex 的审批；Codex 禁止的命令，或需要由人确认的托管规则，仍保持原样 | **不在范围内。** 保留 Codex 的沙箱和升级规则。 | **不在范围内。** 保留沙箱和受信任策略的权威。 |
| `additionalDirectories`、`--add-dir`、`/add-dir` | 模型无需询问即可读取这些目录；编辑则遵循权限模式 | Codex 本来就会无需询问地读取，而允许编辑的唯一方式是将目录设为沙箱的可写根目录，但这样一来，项目的设置就可能自行开放该目录 | 不生效。请自行将目录添加到 `config.toml` 的 `[sandbox_workspace_write] writable_roots` 中 | **保持现有覆盖。** Codex 自身的 `--add-dir` 所添加目录中的指令文件、技能和子代理会被读取（见“完全兼容”）；设置中的 `additionalDirectories` 不会开放任何目录。 | **完整目标。** 在指令发现、读取策略和允许的写入中体现 Claude add-dir 根目录。 |
| Claude Code 自身的检查（不属于规则）：只读命令列表、对命令的路径检查、分类器及其 `autoMode` 设置（`allow`、`soft_deny`、`environment`、`hard_deny`，较新版本）；较新版本新增的检查（针对根目录、主目录或工作目录的 `rm`，部分 `cp`、`mv` 和 `docker` 命令，超长参数）；对解析器无法拆解的命令进行询问；无论规则如何规定，都会对 `.git`、`.claude`、shell 配置文件等发起询问 | 决定哪些操作需要询问 | 决定权属于 Codex 的审批路径，它对命令和路径有自己的判断；同一个调用若由两套机制来判断，结果会相互矛盾 | 没有规则作出决定时，由 Codex 决定，这与处理它自己的工具时一样 | **留给 jjcn。** 保留 Codex 的审批和命令检查。 | **部分目标。** 为受支持的 shell 和文件系统操作补充相匹配的本地解析与策略行为。 |
| 项目的钩子、指令文件、子代理、记忆和设置，在文件夹获得信任后立即生效 | 对文件夹只有一次信任，且只询问一次 | Codex 为项目保留一项信任级别，并在此之外为项目的每个钩子单独保留信任，因此克隆下来的仓库无法自行运行命令 | 标记为不受信任的项目不会加载指令文件、子代理和记忆。项目的 `env`、对 `.mcp.json` 服务器的批准、`allow` 规则、其启用的插件以及对记忆目录的命名，都需要项目处于受信任状态。项目的钩子（以及仅由项目启用的插件所含的钩子）需要等待钩子获得信任（`/hooks` 或 `--dangerously-bypass-hook-trust`）。用户自己的钩子无需这项信任即可运行 | **保持现有覆盖。** 继续执行项目信任和逐个钩子的审批。 | **部分目标。** 统一受信任的配置来源，同时保留对可执行钩子的显式授权。 |
| `WebSearch` 与 Codex 常规搜索配合时：其名称、`allowed_domains` 和 `blocked_domains`，以及匹配它的钩子 | Claude Code 运行的一个工具 | 托管的 `web_search` 工具由模型提供商在模型响应内部运行，模型以自己的格式调用它，而不是把它作为 Codex 可以重命名、传入其他参数或在其前面放置钩子的函数来调用 | 模型继续使用 Codex 的 `web_search`。只有使用 Codex 的独立搜索（`web.run`）时才会提供 `WebSearch`；可以通过 `config.toml` 中的 `[tools.web_search] filters.allowed_domains` 为每次搜索设置允许的域名 | **保持现有覆盖。** 独立搜索使用 Claude 适配器。 | **部分目标。** 为提供可控工具的后端暴露一致的搜索参数和事件。 |
| `ExitPlanMode` 以及匹配它的钩子 | 工具调用会结束Plan 模式，并请求批准计划 | Codex 的Plan 模式以最终答案中的计划结束，而不是以工具调用结束 | 只有 `Stop` 能看到该计划 | **留给 jjcn。** 保留 Codex 的计划完成流程。 | **完整目标。** 新增 ExitPlanMode，附带计划审批请求和对应的钩子事件。 |
| 关闭 Claude 工具集时，钩子匹配器和权限规则中的 `Read`、`Grep`、`Glob`、`WebFetch` 和 `WebSearch` | 各自独立的工具 | Codex 自身的工具集没有这些工具，模型通过 shell 命令读取和搜索 | 这类匹配器永远不会匹配，这类规则也不会生效；shell 命令按 `Bash` 匹配。开启 Claude 工具集后即可使用这些工具 | **保持现有覆盖。** 启用 Claude 工具集时使用 Claude 工具匹配器。 | **部分目标。** 在能够提供类型化参数和结果的情况下映射等效的原生工具。 |
| `Write` 和 `Edit` 直接写入文件 | `Write` 按给定内容写入；`Edit` 以找到的换行符将整个文件写回 | 每次写入都是一个补丁，因此审批、沙箱、补丁事件和该轮次的差异仍由 Codex 负责；补丁会在每个文件末尾加上换行符，并让新增行使用文件首行的换行符 | 未改动的行保留原有换行符；如果文件在读取后发生变化，写入就会失败 | **留给 jjcn。** 保留基于补丁的写入和审批。 | **完整目标。** 通过 jjcn 的文件、差异和检查点流水线写入字节并保留换行符。 |
| 作为独立操作的 `Glob`、`Grep` 和 `WebFetch` | 不是命令的工具调用 | 这一层没有自行访问文件系统或网络的方式，只有命令才会经过 Codex 的沙箱、网络代理和命令规则 | 每个操作都是该轮次中的一条命令（`rg`、`curl`），会作为命令显示，在要求对命令进行审批的策略下会被询问，并且需要运行命令的机器上已安装相应程序 | **保持现有覆盖。** 使用委托的命令实现。 | **部分目标。** 在执行器支持等效策略和事件上报的场景中，实现原生文件搜索与获取。 |
| 插件的输出样式和通道，以及配置 Claude Code 界面的文件（`statusLine`、`outputStyle`、加载动画设置等） | 会使用 | 它们配置的是 Claude Code 自身的程序，而该程序并未运行 | 声明或设置这些内容的插件会被整体禁用，除非它列在 `[claude.plugins] enable` 中（见“使用哪些插件”） | **留给 jjcn。** 保留 Codex 的插件与显示模型。 | **部分目标。** 通过 jjcn 的原生集成加载受支持的输出样式、状态栏和本地通道。 |
| 插件的保存状态（`CLAUDE_PLUGIN_DATA`），以及从 Codex 管理这些插件（较新版本新增 `claude plugin init`、`configure`、`details`、`eval`、`test`、`tag`、`prune`、`restore-set-aside`、`install --marketplace`、`--config` 和 `--json`） | 一个数据目录；`/plugin` | 这些插件仍由 Claude Code 安装，Codex 从它们的安装路径加载，不会自行安装，也不会为它们向 Claude Code 的目录写入任何内容 | `CLAUDE_PLUGIN_DATA` 是 Codex 自己的目录（`$CODEX_HOME/plugins/data/...`），因此状态不会共享；安装、启用和禁用请在 Claude Code 中进行 | **留给 jjcn。** 通过现有路径读取已安装的 Claude 插件。 | **部分目标。** 在兼容的本地注册表与显式状态目录之上，实现 Claude 插件管理。 |
| 插件 MCP 服务器的名称（`plugin:<plugin>:<server>`） | 带前缀 | Codex 的插件加载器按服务器文件中的名称来命名服务器，工具名称和权限规则也沿用该名称 | 使用各自文件给出的名称。如果两个插件的服务器同名，则使用按 id 排在前面的插件所提供的服务器 | **留给 jjcn。** 保留 Codex 的 MCP 工具标识。 | **完整目标。** 在注册、权限和钩子中一致地使用 Claude 插件的 MCP 命名空间。 |
| `sandbox.*` 设置（`enabled`、`excludedCommands`、`allowUnsandboxedCommands`、`filesystem.*`、`network.*`；较新版本中的 `filesystem.disabled`、`credentials`、`ripgrep`、`allowAppleEvents`、`allowNestedUserNamespaces`、`network.strictAllowlist`、`network.tlsTerminate`），以及为沙箱提供输入的权限规则 | 一个默认关闭、需显式开启的沙箱，由这些设置以及 `Edit`、`Read` 和 `WebFetch` 规则构建；沙箱中的命令无需审批 | Codex 的沙箱始终存在，且仅由 Codex 的配置设定；项目可写的文件不得扩大它的范围 | 不会读取。请在 `config.toml` 中设置 `sandbox_mode`、`[sandbox_workspace_write]` 和托管的网络代理 | **留给 jjcn。** 保留 Codex 的沙箱配置。 | **部分目标。** 将可移植的文件系统与网络策略映射到 jjcn 的沙箱。平台特定的选项需要匹配的后端。 |
| 凭据与提供商：`apiKeyHelper`、`awsAuthRefresh`、`forceLoginMethod`、`forceLoginGatewayUrl`、`ANTHROPIC_WORKSPACE_ID`、`CLAUDE_CODE_GATEWAY_HINT_HEADERS`，以及 Bedrock、Vertex 和网关变量 | 说明 Claude Code 如何访问 Anthropic 的模型 | 它们属于 Codex 不会与之通信的提供商 | 不会读取。使用 Codex 的 `model_providers` 和它自己的登录方式 | **不在范围内。** 使用 Codex 的提供商和凭据设置。 | **不在范围内。** 使用所在运行环境支持的提供商和凭据存储。 |
| 在 Anthropic 侧运行的工具和连接器：定时云任务（`RemoteTrigger`）、Artifacts、claude.ai 的 MCP 连接器、Remote Control 和 Claude Code on the web；较新版本中的 `Artifact` 和 `SendFeedback` 工具、`claude ultrareview`、Claude apps 网关，以及从 claude.ai 同步的技能和插件（`syncClaudeAiSkills`、`syncClaudeAiPlugins`） | 需要 claude.ai 登录 | 它们需要 Anthropic 的服务和账号 | 不存在 | **不在范围内。** 使用可用的提供商和集成。 | **不在范围内。** Anthropic 账号和云服务需要各自的后端。 |
| 较新版本的界面设置：`tui`、`autoScrollEnabled`、`maxProseWidth`、`timeFormat`、`timeZone`、`spellcheck`、`vimInsertModeRemaps`、`emojiCompletionEnabled`、`wheelScrollAccelerationEnabled`、`footerLinksRegexes`、`prUrlTemplate`、`subagentStatusLine`、`axScreenReader`、`~/.claude/themes/` 中的主题、`CLAUDE_CODE_DISABLE_ALTERNATE_SCREEN`、`CLAUDE_CODE_HIDE_CWD`，以及状态栏的新输入 | 配置 Claude Code 的终端界面 | 它们配置的是 Claude Code 自身的程序，而该程序并未运行 | 不会读取。最接近的是 `config.toml` 中的 `[tui]`（`alternate_screen`、`status_line`、`[tui.keymap]`） | **留给 jjcn。** 保留 Codex 的 TUI 设置。 | **部分目标。** 在 jjcn TUI 具备相应底层能力时，支持选定的本地设置、主题和状态栏输入。 |
| Anthropic 的提示缓存和价格：`promptCacheTtl`、`subagentPromptCacheTtl`、代理的 `experimental.cacheTtl`、`modelPricing`、`/cost` 和状态栏中的缓存数据 | 较新版本（2.1.243 至 2.1.260） | 它们涉及 Anthropic 的提示缓存及其价格 | Codex 自己的缓存与用量显示 | **不在范围内。** 使用模型提供商的缓存和用量信息。 | **不在范围内。** 使用当前提供商的缓存控制和定价。 |

### 不在范围内

这些功能不在 ccn 的范围内，也不在 jjcn 的范围内。第三列给出 Codex 中最接近的做法。

| 功能 | Claude Code | Codex 目前的情况，以及最接近的功能 | ccn 状态 | jjcn |
| --- | --- | --- | --- | --- |
| `WebFetch`：预先批准的文档主机 | 无需询问即可抓取 | 不会自行允许请求。最接近的是一条 `WebFetch(domain:...)` 允许规则，或托管网络代理所允许的主机 | **不在范围内。** 保留现有的网络权限策略。 | **不在范围内。** 对文档主机保留现有的网络权限策略。 |
| 本文档所列之外的设置键 | 已应用 | 不读取。最接近的是 `config.toml` 中用途相同的键（如果 Codex 有的话） | **不在范围内。** 具体的键会在各自的行中考虑。 | **不在范围内。** 随着范围确定，逐一跟踪各项受支持的设置。 |
| `fastMode` | 部分模型的一种更快的输出模式 | 不读取。最接近的是 `config.toml` 中的 `service_tier` | **不在范围内。** 继续使用模型提供商的服务层级。 | **不在范围内。** 继续使用提供商原生的速度设置。 |
