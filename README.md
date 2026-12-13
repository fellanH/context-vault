# context-vault

[![release](https://img.shields.io/github/v/release/fellanH/context-vault)](https://github.com/fellanH/context-vault/releases/latest)
[![license](https://img.shields.io/github/license/fellanH/context-vault)](./LICENSE)

Persistent memory for AI agents: your agent saves what it learns and finds it again in the next session, in any tool you use.

<p align="center">
  <img src="assets/vault-brain.png" alt="Vault Brain — 3D knowledge graph visualization showing nodes, edges, and hub detection" width="800">
</p>

## Quick start

**Claude Code.** Install the plugin, then sign in once:

```
/plugin marketplace add fellanH/context-vault
/plugin install context-vault@context-vault
```

Type `/mcp`, pick `plugin:context-vault:context-vault` and sign in in the browser that opens. That's it: your agent has the vault's tools, and each message you send gets up to three vault entries it is plainly about added beside it, one line each with the id to open them by. When nothing fits, nothing is added.

**Other clients** (Cursor, Claude Desktop, Codex, claude.ai, ChatGPT and more): add the MCP address and sign in when it asks. Steps per client are on the [connect page](https://app.context-vault.com/mcp/connect).

```
https://api.context-vault.com/mcp
```

**Try it.** Save something, naming the vault so your agent doesn't keep it in its own memory:

> Save to my vault: our staging bucket is called aurora-gravel-17

Then, in a fresh session, ask "what is our staging bucket called?". Browse and edit everything at [app.context-vault.com](https://app.context-vault.com).

## What it does

- **Save**: insights, decisions, patterns, references. Your agent writes them as you work.
- **Search**: full-text search in natural language, across every vault you have.
- **Recall**: in Claude Code, the entries a message is about arrive with the message, so the agent doesn't have to remember to look.

## This repository

This repository is the home of the Context Vault plugins. They are edited here directly.

- `plugins/context-vault/` and `.claude-plugin/marketplace.json`: the Claude Code plugin (the hosted MCP server plus the prompt-recall hook).
- `plugins/context-vault-openai/`: a portable plugin package for ChatGPT and Codex (beta, not yet listed in a directory). See its README.
- `.github/scripts/check-plugins.mjs`: checks (run it with `node .github/scripts/check-plugins.mjs`) that the plugin JSON parses and the recall hook calls `recall` with the prompt and the session id.
- `crates/` and `packages/`: the source of the original local engine. It is retired and no longer offered as an install; Context Vault is the hosted vault.

Issues and ideas: [GitHub issues](https://github.com/fellanH/context-vault/issues).
