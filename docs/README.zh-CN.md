<p align="center"><a href="../README.md">English</a> | <a href="README.es.md">Español</a> | <a href="README.fr.md">Français</a> | <a href="README.de.md">Deutsch</a> | <a href="README.nl.md">Nederlands</a> | <a href="README.pt-BR.md">Português (Brasil)</a> | 简体中文 | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a></p>
<p align="center"><sub>本译文对应英文 README 0.4.2 版本。</sub></p>
<p align="center"><a href="https://laaielichter.github.io/Agentdisk/"><img src="assets/social.jpg" alt="agentdisk —— 清理杂物，保留工作。" width="1000"></a></p>
<p align="center"><img src="logo.svg" width="60" height="60" alt="agentdisk 磁盘图标"></p>
<h1 align="center">agentdisk</h1>
<p align="center"><a href="https://laaielichter.github.io/Agentdisk/">网站</a> · <a href="https://laaielichter.github.io/Agentdisk/#install">获取 agentdisk</a> · <a href="clients.md">连接你的智能体</a></p>
<p align="center"><b>面向 AI 编程智能体的可撤销磁盘清理工具。查看 Claude Code、Cursor、Codex 等 40 个以上智能体在你的磁盘上留下了什么，<br>提前判断下一批 worktree 是否放得下，并在不丢工作的情况下找回空间。</b></p>
<p align="center">
  <a href="https://github.com/laaielichter/Agentdisk/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/laaielichter/Agentdisk/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/laaielichter/Agentdisk/releases/latest"><img alt="最新版本" src="https://img.shields.io/github/v/release/laaielichter/Agentdisk"></a>
  <a href="../LICENSE"><img alt="许可证：MIT 或 Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue"></a>
  <img alt="平台：Windows、macOS、Linux" src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-informational">
  <a href="clients.md"><img alt="MCP 服务器" src="https://img.shields.io/badge/MCP-server-8A2BE2"></a>
  <a href="#支持的智能体和工具"><img alt="43 个智能体和工具" src="https://img.shields.io/badge/agents%20and%20tools-43-2b7564"></a>
  <a href="https://github.com/laaielichter/Agentdisk/stargazers"><img alt="GitHub 星标" src="https://img.shields.io/github/stars/laaielichter/Agentdisk?style=social"></a>
</p>
<p align="center">
  <img src="demo.gif" alt="agentdisk 扫描智能体 worktree 和构建目录，生成清理计划，并解释为何保留含有 .env 文件的 worktree" width="900">
  <br><sub>在装有示例项目的测试机器上的真实输出。</sub>
</p>

agentdisk 是一个单二进制 CLI 和 **MCP 服务器**，用于查找 AI 编程智能体遗留的 Git worktree、
checkpoint、会话记录，以及重复的 `node_modules`、`.venv`、`target/` 和 `.godot/` 目录。它会显示
*真正* 可以回收的空间，并且只清理安全的内容，支持撤销。

## 快速开始

[一条命令安装](#安装)，然后：

```sh
agentdisk scan -p ~/Projects
```

你将得到三张表（智能体和工具数据、worktree、依赖和构建目录）、可回收空间摘要，以及每个智能体自己会清理的内容。磁盘上不会有任何改变。

然后，如果想找回空间：

```sh
agentdisk plan -p ~/Projects     # a plan; moves nothing
agentdisk apply <plan-id>        # you type a code; items move to quarantine
agentdisk restore <plan-id>      # changed your mind? everything goes back
```

### 让你的智能体先询问

连接 [MCP 服务器](#在你的智能体中使用mcp-服务器) 后，智能体可以在磁盘被填满之前检查：

```text
You     Start 40 agents on this repo, each in its own worktree.

Agent   agentdisk_fit { "path": ".", "worktrees": 40 }

        agentdisk fit: NO, it does not fit
          One worktree:  1.42 GiB (28.62 MiB files, 1.40 GiB dependencies and build output)
          Needed:        57.00 GiB for 40 worktree(s)
          Room for:      26 worktree(s)
        Free 19.69 GiB first: agentdisk plan -p <projects folder> --free 20

Agent   There is room for 26 now. I can prepare a plan that frees 20 GB. You approve it in your terminal.
```

<sub>示例对话；数字来自示例仓库，输出已精简。</sub>

### 用示例数据试用

在已安装 Git 的 macOS 或 Linux 代码检出中，运行 [`./scripts/sample-projects.sh`](https://github.com/laaielichter/agentdisk/blob/main/scripts/sample-projects.sh)。它会创建一个临时工作区，并打印扫描、制定计划和在终端中试用 apply 与 restore 的命令。示例包含旧的 Node 和 Rust 构建、一个较新的构建以及两个 worktree。使用打印出的 `explain` 命令查看为何保留含示例 `.env` 的 worktree。

需要为特定目标腾出空间？直接按要求指定：

```sh
agentdisk fit ~/Projects/app --worktrees 5   # will five more worktrees fit?
agentdisk plan -p ~/Projects --free 20       # plan just enough to free 20 GB, cheapest to rebuild first
```

## 为什么选择 agentdisk？

- **看清并行智能体的真实开销。** 每个智能体 worktree 都有自己的 `node_modules`、`.venv`、`target/` 或 `.godot/`。agentdisk 把它们按智能体汇总到一张表里。
- **相信这些数字。** 硬链接的文件（pnpm、uv）只计一次，“可回收”只统计真正会释放的字节。
- **开始之前就知道。** `fit` 会在磁盘中途写满之前告诉智能体新的 worktree 或大型构建是否放得下。
- **清理而不丢工作。** 含未提交文件、`.env`、运行中智能体的锁或不在任何分支上的提交的 worktree 绝不会被碰。会话记录和记忆绝不进入计划。
- **任何操作都可撤销。** 清理先把项目移入隔离区；删除是之后单独的步骤。
- **由人做主。** 只有在终端前的人才能应用计划。AI 智能体只能扫描、解释和制定计划。

## 安装

Linux 和 macOS，也支持服务器、容器和 ARM：

```sh
curl -fsSL https://raw.githubusercontent.com/laaielichter/Agentdisk/main/scripts/install.sh | sh
```

Windows，在 PowerShell 中：

```powershell
irm https://raw.githubusercontent.com/laaielichter/Agentdisk/main/scripts/install.ps1 | iex
```

脚本会从最新版本下载一个二进制文件，校验其 SHA-256，并只安装给当前用户
（`~/.local/bin` 或 `%LOCALAPPDATA%\Programs\agentdisk`）。不需要 root，也不需要 Rust。
[install.sh](../scripts/install.sh) 和 [install.ps1](../scripts/install.ps1) 顶部列出了其他目录、版本或镜像的设置。

有 Node.js 时，无需预先安装：`npx @laaielichter/agentdisk scan -p ~/Projects`。npm 包中包含
相同的二进制文件，没有依赖，也没有安装脚本。

手动安装：从 [Releases 页面](https://github.com/laaielichter/agentdisk/releases/latest) 获取适用于你系统的压缩包，
解压并把 `agentdisk` 放到 `PATH` 中。`SHA256SUMS.txt` 列出了校验和。

或者使用 [Rust](https://rustup.rs) 1.82 或更高版本从源码构建：

```sh
git clone https://github.com/laaielichter/agentdisk
cd agentdisk
cargo install --locked --path crates/agentdisk-cli
```

在 Windows 代码检出中，`.\scripts\install.ps1` 做同样的事。确认可用：`agentdisk --version`

## 命令

| 命令 | 作用 | 会改变磁盘吗？ |
|---|---|---|
| `scan [-p dir] [--top N] [--min-mb N] [--full-paths] [--compare file]` | 智能体和工具数据、worktree、构建目录，以及自保存扫描以来的变化。`--top` 和 `--min-mb` 只保留最大的行 | 否 |
| `explain <dir>` | 目录是什么、由谁创建、能否清理以及原因 | 否 |
| `size <dir>` | 大小、磁盘占用、删除后释放的空间 | 否 |
| `advise [-p dir]` | 共享存储（pnpm、uv）、重复项、缓存、Docker/WSL 磁盘、智能体设置 | 否 |
| `fit [repo] [--worktrees N] [--need GB] [--at dir]` | 新的 worktree、大型安装或构建是否还放得下？退出码 0 是，1 否 | 否 |
| `check [--path dir]` | 空间不足、主目录所在磁盘和工作磁盘、worktree 堆积时的快速警告（用于 hook） | 否 |
| `adapters` | 已知哪些智能体和工具，以及在本机找到了哪些 | 否 |
| `plan [-p dir] [--free GB] [--full-paths]` | 保存清理计划；带 `--free` 时只规划所需空间 | 写入计划文件 |
| `plans` | 按最新优先列出已保存计划，含大小及是否已应用 | 否 |
| `plans --prune [--older-than DAYS] [--dry-run]` | 删除无人需要的计划文件：空的、已恢复和已清除的计划，以及超过 30 天（或 DAYS）从未应用的计划。绝不删除已应用的计划。`--dry-run` 只列出 | 删除计划文件 |
| `quarantine [--full-paths]` | 之前清理移入隔离区的项目，含计划 ID 和原始路径 | 否 |
| `apply <id>` | 将计划项移到隔离区（要求输入代码）。配合计划中的项目编号使用 `--only 1,3` 或 `--skip 2`，或用 `--pick` 从列表中选择 | 移动文件 |
| `restore <id>` | 放回原处 | 移动文件 |
| `purge` | 删除隔离超过 7 天的项目（会询问你） | 删除 |
| `compact <dir>` | 对主要读取的目录使用 Windows WOF 压缩 | 压缩 |
| `mcp` | 基于 stdio 的 MCP 服务器 | 否 |

重定向或通过管道的 `scan`、`plan` 和 `quarantine` 表格显示完整路径。在终端中也要显示完整路径时使用 `--full-paths`。

每个读取命令都有 `--json`。参见 [JSON 格式和示例](json.md)。
用 `agentdisk config --init` 保存一次你的项目目录。
快速 `check` 也会使用配置的适配器目录以及警告阈值 `min_free_gb` 和
`max_worktrees`（默认均为 20）。其 CLI 选项会覆盖这些阈值。

## 查看增长情况

保存快照，然后与之后对同一批目录的扫描比较：

```sh
agentdisk scan -p ./projects --json > last.json
agentdisk scan -p ./projects --compare last.json
```

在 Windows PowerShell 5.1 中，将快照保存为 UTF-8：

```powershell
agentdisk scan -p .\projects --json | Out-File last.json -Encoding utf8
```

比较会显示可用空间和总计的变化，以及按分配大小变化最大的十个项目。加上 `--json` 可得到脚本可读取的 `changes` 对象。

## 清理什么是安全的

在 `config.toml` 中使用 `keep = ["{home}/Projects/*/Library"]`，可让目录在扫描中可见但不参与清理。计划也会跳过受保护路径内的目录，以及会移动受保护目录的父目录。相对 keep 路径从主目录开始。已保存的计划在应用时会再次检查当前 keep 列表。如果无法读取配置或某个 keep 路径，清理会跳过候选并说明原因。

| 类型 | 何时进入计划… | 绝不进入… |
|---|---|---|
| 智能体 worktree | 干净、闲置 7 天以上、未锁定、提交在分支上 | 有未提交或未跟踪的文件、非构建输出的被忽略文件（如 `.env`）、被锁定、主 worktree |
| 构建目录（[完整列表和标记文件](build-folders.md)） | 存在标记文件、被 Git 忽略、闲置达到 `build_days`（默认 14 天） | 被 Git 跟踪、其编辑器正在运行（Godot、Unity、Unreal）、所有文件通过硬链接共享 |
| 智能体日志和缓存 | 标记为可重新生成、闲置达到 `worktree_days`（默认 7 天）、智能体未运行 | — |
| 会话记录、checkpoint、记忆、设置、模型、SDK 下载 | — | **总是报告，绝不规划** |

分支始终保留。隔离区位于同一磁盘，因此 `apply` 是即时的。

## 在你的智能体中使用（MCP 服务器）

`agentdisk mcp` 提供只读工具（`agentdisk_scan`、`agentdisk_explain`、`agentdisk_size`、
`agentdisk_advise`、`agentdisk_fit`、`agentdisk_check`、`agentdisk_quarantine`）以及 `agentdisk_plan`。没有
移动或删除文件的工具。回答默认简短（最大的 20 行），`json: true` 返回与命令行相同的 JSON。

**Claude Code 插件**（MCP 服务器 + skill + 会话开始时的磁盘检查）：

```
/plugin marketplace add laaielichter/agentdisk
/plugin install agentdisk@agentdisk
```

已经在用 ReversePort marketplace？`/plugin install agentdisk@reverseport` 也可以。插件会启动
`agentdisk` 二进制，所以请先[安装](#安装)。

**Cursor、Codex、GitHub Copilot、Gemini CLI、Cline、Windsurf、Kiro、Zed、OpenCode：** 参见 [docs/clients.md](clients.md)。

## 支持的智能体和工具

Claude Code · Cursor · OpenAI Codex · GitHub Copilot · Gemini CLI · Google Antigravity · Cline · Roo Code · Kilo Code ·
Windsurf · Kiro · OpenCode · Amp · Factory Droid · Aider · Zed · Continue · Crush · goose · Qwen Code · Kimi Code · Rovo Dev CLI ·
gptme · Letta Code · Claude Squad · Superset · Sculptor · Nimbalyst · Emdash · Tabnine ·
Mistral Vibe · OpenHands · OpenClaw · Hermes Agent · pi · Conductor · Vibe Kanban · Ollama · LM Studio ·
Hugging Face 缓存 · Godot 编辑器 · Playwright · ReversePort

每个都是一个小 TOML 文件。缺少某个，或路径变了？[添加适配器](adapters.md)。

## 对比

| | agentdisk | 磁盘分析工具（WizTree、dua、WinDirStat） | 构建清理工具（kondo、npkill） | 智能体自带清理 |
|---|---|---|---|---|
| 知道目录由哪个智能体创建 | 是，43 个智能体和工具 | 否 | 否 | 只知道自己的 |
| 知道什么可以安全删除 | 是，带 Git 检查 | 否 | 只限构建目录 | 只限自己的数据 |
| 硬链接字节只计一次 | 是 | 部分 | 否 | — |
| 撤销 | 隔离区 + 恢复 | 否 | 否 | 各不相同 |
| 告知新 worktree 或构建是否放得下 | 是，`fit` | 否 | 否 | 否 |
| 只规划所需的空间 | 是，`plan --free` | 否 | 否 | 否 |
| 可供 AI 智能体使用 | MCP 服务器（只读 + 计划）、JSON | 部分支持 JSON | 部分支持 JSON | — |
| 不做的事 | 无 GUI；暂不把写时复制克隆计为共享 | | | |

## 为什么不直接压缩？

压缩能让代码和构建产物缩小约 1.3–2 倍，但对 `.git`、图片、
音频和视频几乎无效。最大的浪费是重复。`agentdisk advise` 会指出共享存储、
写时复制克隆以及智能体自身的限制；`agentdisk compact` 处理 Windows 上主要读取的目录。

## 常见问题

**会删掉我的工作吗？** 不会自己删。扫描从不写入。计划不移动任何东西。`apply` 需要你
输入代码，且只把项目移到隔离区。只有 `purge` 才删除，而且也会询问你。

**我的 AI 智能体能替我清理吗？** 它可以制定计划并给你命令。应用由你来做。

**会把数据发到哪里吗？** 不会。它在本地运行，没有网络代码。

**为什么有些显示为“undocumented”？** 有些智能体没有公开其数据存储位置。这些路径
来自用户报告，只做报告。

## 已知限制

- 写时复制克隆（ReFS 块克隆、APFS 克隆、Btrfs reflink）仍按独立空间计算。
- “正在使用”检测：Windows 拒绝移动已打开的目录；Linux 检查打开的文件；macOS 依赖闲置时间和编辑器检测。
- 智能体的存储路径会随版本变化；`agentdisk adapters` 显示在你的机器上找到了什么。

## 姊妹工具

同一作者的本地开源工具，各有自己的 MCP 服务器。

- [**Stashpad**](https://github.com/laaielichter/stashpad)：供智能体使用、可读可改可信的记忆。带来源和日期的纯 Markdown 文件，以及
  智能体写入的审查队列。
- [**ReversePort**](https://github.com/laaielichter/reverseport)：逆向分析应用、游戏、二进制文件和网站，并在 Godot、Unity、Unreal、three.js
  和各种语言之间移植。

在 Claude Code 中，一个 marketplace 就能装齐三个：`/plugin marketplace add laaielichter/reverseport`，
然后 `/plugin install reverseport@reverseport`、`stashpad@reverseport` 或 `agentdisk@reverseport`。

## 参与贡献

欢迎最多的贡献是更多智能体的适配器。参见 [CONTRIBUTING.md](../CONTRIBUTING.md) 和
[docs/adapters.md](adapters.md)。各版本变化：[CHANGELOG.md](../CHANGELOG.md)。

## 支持项目

如果 agentdisk 对你有用，在 GitHub 上点一个 ⭐ 能帮助其他人找到它。

感谢所有贡献者：[@ViktorBystrov72](https://github.com/ViktorBystrov72)、[@dannyward630](https://github.com/dannyward630)、[@ariktadas144](https://github.com/ariktadas144)、[@Golden007-prog](https://github.com/Golden007-prog) 和 [@Beehtrix](https://github.com/Beehtrix)。

## 许可证

可选择 [MIT](../LICENSE) 或 [Apache-2.0](../LICENSE-APACHE) 许可。
