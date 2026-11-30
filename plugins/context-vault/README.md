# Context Vault for Claude Code

Persistent memory for your agent: it saves what it learns to your hosted Context Vault and finds it again in later sessions.

## What it adds

- **The Context Vault MCP server** (`https://api.context-vault.com/mcp`): tools to search, read, save and update your vault entries. You sign in once with `/mcp`; it uses OAuth, and no API key is stored.
- **Prompt recall** (a `UserPromptSubmit` hook): on each message you send, up to three vault entries the message is plainly about are added beside it, one line each with the id to open them by. When nothing fits, nothing is added.

## What is sent where

Prompt recall sends the text of each message you send in Claude Code to your own vault at `api.context-vault.com`, to find the entries it is about. The message is used only to answer that request; it is not saved to your vault or your account. To show an entry only once per session, the ids of entries already shown in a session are kept for up to 2 days. Nothing is sent before you sign in. Privacy policy: https://context-vault.com/privacy

To stop sending messages, disable or uninstall the plugin: `/plugin disable context-vault@context-vault`.

## Install

```
/plugin marketplace add fellanH/context-vault
/plugin install context-vault@context-vault
```

Then type `/mcp`, pick `plugin:context-vault:context-vault` and sign in. A free account holds 1 vault and 25,000 entries.
