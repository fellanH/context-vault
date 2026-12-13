# Context Vault plugin for ChatGPT and Codex (beta)

A portable plugin package ([agent-plugins.org](https://agent-plugins.org) manifest, with an OpenAI extension block) for the hosted Context Vault MCP server at `https://api.context-vault.com/mcp`.

It holds the manifest, the remote MCP configuration, two skills (setup, and finding and saving memories) and the Context Vault icon. No credentials or personal data are packaged. It has not been submitted to a public directory, and it carries no registered ChatGPT connection id.

**Tools it exposes:** search, get, browse, create, and revision-safe update. Delete, team, export and encrypted-record tools are not exposed.

**Sign-in:** OAuth, discovered from the server's protected-resource metadata and its 401 challenge. The portable MCP schema currently rejects per-server `extensions`, so `mcp.json` holds only the transport and the URL; the server enforces authentication.

**Local test:** copy this directory somewhere disposable, change only the MCP URL in `mcp.json` to your development HTTPS endpoint, link it through the host's custom MCP server flow and sign in with a test account.

**Before public listing:** this still needs a current directory review, privacy and terms metadata, a review account and a real ChatGPT end-to-end test.
