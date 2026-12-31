# Connect agentdisk to your agent

[Install the `agentdisk` binary](../README.md#install) first, so `agentdisk` runs from a terminal.
Every client below starts the same stdio server: `agentdisk mcp`.

With Node.js there is nothing to install first: use the command `npx` with the arguments `-y`, `@laaielichter/agentdisk` and `mcp`
instead of `agentdisk` and `mcp`.

The MCP server offers read-only tools plus `agentdisk_plan`. It has **no** tool to apply,
restore, purge or compact: only you can do that, in your own terminal.

## Claude Code

As a plugin (MCP server + skill + a SessionStart disk check):

```
/plugin marketplace add laaielichter/agentdisk
/plugin install agentdisk@agentdisk
```

Or only the MCP server:

```
claude mcp add agentdisk -- agentdisk mcp
```

## Cursor — `~/.cursor/mcp.json` or `.cursor/mcp.json`

```json
{ "mcpServers": { "agentdisk": { "command": "agentdisk", "args": ["mcp"] } } }
```

Optional rule (`.cursor/rules/agentdisk.mdc`): "Before creating worktrees or large builds, call agentdisk_fit."

## OpenAI Codex — `~/.codex/config.toml`

```toml
[mcp_servers.agentdisk]
command = "agentdisk"
args = ["mcp"]
```

## GitHub Copilot in VS Code — `.vscode/mcp.json`

```json
{ "servers": { "agentdisk": { "type": "stdio", "command": "agentdisk", "args": ["mcp"] } } }
```

## Gemini CLI

```
gemini extensions install https://github.com/laaielichter/agentdisk
```

## Cline — MCP settings file

In VS Code, open Cline, click the **MCP Servers** icon at the top of the Cline panel, open the
**Installed** tab, and click **Configure MCP Servers**. That opens `cline_mcp_settings.json`:

- macOS: `~/Library/Application Support/Code/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json`
- Windows: `%APPDATA%\Code\User\globalStorage\saoudrizwan.claude-dev\settings\cline_mcp_settings.json`
- Linux: `~/.config/Code/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json`

Add the server:

```json
{
  "mcpServers": {
    "agentdisk": {
      "command": "agentdisk",
      "args": ["mcp"],
      "disabled": false,
      "autoApprove": []
    }
  }
}
```

Save the file. The Cline **Installed** tab shows `agentdisk` as enabled; if it is red, check that
`agentdisk --version` works in a terminal on your `PATH`. To see it work, ask Cline: "will 5 more
worktrees fit in this repo?" and it calls `agentdisk_fit`.

## OpenCode — `~/.config/opencode/opencode.json` or `opencode.json` in the project

Add the server under `mcp.servers`:

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "servers": {
      "agentdisk": {
        "type": "local",
        "command": ["agentdisk", "mcp"]
      }
    }
  }
}
```

Or add it from the terminal in the project:

```
opencode mcp add agentdisk -- agentdisk mcp
```

Run `opencode mcp list`: `agentdisk` shows as `connected`. To see it work, start
`opencode` and ask: "will 5 more worktrees fit in this repo?" and it calls `agentdisk_fit`.

## Roo Code, Kilo Code, Windsurf, Kiro, Zed, Continue, Amp, and other clients

Add an MCP server with command `agentdisk` and arguments `mcp` in the client's MCP settings.
The JSON shape is the same as the Cursor example.

## Any agent without MCP

Point it at `AGENTS.md` in this repo, or let it call the CLI with `--json`.
`agentdisk fit <repo> --worktrees N` answers with its exit code: 0 it fits, 1 it does not.

## Stop a CI job before the disk fills up

`agentdisk check` exits 0 by default so it is safe in hooks. Add `--strict` in a CI job to fail the build when space is low or agent worktrees pile up:

```sh
agentdisk check --strict --min-free-gb 10 --max-worktrees 20
```

It prints the same warnings as without `--strict` and exits 1 when there is one, 0 when there is none, and 2 for wrong use. It also works with `--json` and `--quiet`.
