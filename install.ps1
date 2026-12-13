# The local context-vault engine is retired; this script no longer installs anything.
#
#   irm https://raw.githubusercontent.com/fellanH/context-vault/main/install.ps1 | iex
#
# No `exit` here: under `iex` it would close the caller's PowerShell window.
Write-Host @'
context-vault: the local engine is retired, so there is nothing to install here.

Context Vault is now the hosted vault.

  Claude Code:
    /plugin marketplace add fellanH/context-vault
    /plugin install context-vault@context-vault
    then /mcp, pick plugin:context-vault:context-vault, and sign in.

  Other clients (Cursor, Claude Desktop, Codex, ChatGPT and more):
    add https://api.context-vault.com/mcp as an MCP server and sign in.
    Steps per client: https://app.context-vault.com/mcp/connect

The last local binaries stay on the v4.0.4 release page:
  https://github.com/fellanH/context-vault/releases/tag/v4.0.4
'@
