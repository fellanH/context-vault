---
name: context-vault-setup
description: Set up the Context Vault plugin, verify access to the linked personal vault, and explain its read and write permissions.
---

Help the user link Context Vault through the host's OAuth connection flow. Never request passwords, API keys or client encryption secrets in chat. The plugin connects to the account's personal hosted vault, not automatically to files on the user's computer.

Explain that retrieved records are shared with the AI client. The user may grant read access and optionally create/update access; the beta does not expose team vaults, encrypted vaults, deletion or bulk export. It does not collect ChatGPT history.

Verify linking with `list_context` using a limit of one. Do not read a full record or save a test memory unless that is needed for the user's request. If authorization needs another scope, use the host's linking UI. If the server is unavailable, report that limitation rather than claiming setup succeeded.

Connections can be revoked at https://app.context-vault.com/settings/connections. After access is verified, tell the user they can ask to find a prior decision or save a specific memory.
