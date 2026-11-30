# Claude Code: the Context Vault plugin

The plugin connects Claude Code to your hosted vault (app.context-vault.com) and adds prompt recall: each message you send is matched against your vault, and up to three entries it is plainly about are added beside it, one line each with the id to open them by. When nothing fits, nothing is added. There is no API key to make or store; it uses the sign-in you give the vault's MCP server.

## Install

```
/plugin marketplace add fellanH/context-vault
/plugin install context-vault@context-vault
```

Then sign in once: open `/mcp`, pick `plugin:context-vault:context-vault`, and sign in to Context Vault in the browser. Until you do, the recall hook has nothing to ask and each message carries a small hook notice; Claude Code also shows a startup notice for a server that needs sign-in.

## What Claude sees

```
From your Context Vault (entries that may bear on this message; open one with get_entry and its id):
- Staging deploys: the watchdog and its runbook (insight, 01J9Z3EXAMPLE0000000000000)
```

## How it decides

The hook calls the vault's `recall` tool with your message. The vault drops filler and instructions ("go", "looks good, ship it", "read", "fix"), skips session logs and raw collector output, and scores each entry by the share of the message's words it holds, rare words weighing more and the title counting half. A question inside a longer message is also scored on its own, so wrapper words do not drown it. An entry is returned only above the vault's own cutoff, with two of the message's words in its title or one rare name ("docs.example.com"). An empty answer means say nothing.

Each entry is shown at most once per Claude Code session. The hook waits at most 3 s and never blocks a message: on a timeout or an error the message goes on without hints.

## Turn it off

`/plugin disable context-vault@context-vault` (or uninstall). The vault's other tools go with it.
