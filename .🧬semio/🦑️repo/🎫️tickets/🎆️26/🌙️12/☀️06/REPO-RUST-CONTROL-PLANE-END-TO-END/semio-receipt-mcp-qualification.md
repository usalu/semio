# Semio Receipt MCP Qualification

The installed Codex MCP connection and both native stdio server generations expose the old `cache_status` input schema. They accept `agent`, `area`, `budget`, `deep`, `language`, `tasks`, `tool`, and `workers`. All three refused `action_key` and `task` during argument binding, before invoking the command. The source and generated operation catalogues both declare the receipt arguments on `cache status`. The MCP policy keeps the existing bound `--json` flag. The independent Ajv adapter accepted the receipt vector and matched all 138 neutral argument outcomes in `20261216T220910084Z-55336-jh0m62`.

[The signed-release driver](action-receipt-mcp.py) verifies the released frontend and Products custody, opens its native MCP stdio endpoint, checks receipt fields in `tools/list`, and calls `cache_status` for the live Go action, a different task using the same key, and an absent key. It checks the forwarded native argv and structured result, and compares physical Products inventory and signed release identities around the exchange.

The signed q4 control reported neither field in discovery and rejected both in `tools/call`, without a build envelope. Products and release identities were unchanged (`20261216T221032187Z-56200-yq7jcy`). A signed release containing the new catalogues is required to exercise the successful public MCP path. The focused Cargo test was cancelled with exit 130 (`20261216T220821283Z-54008-655tap`) to release the shared ingress for the frozen release build.

```sh
repo tools exec --tool=semio --light --language=en python -- \
  '<ticket>/action-receipt-mcp.py' --producer '<successful run>' \
  --source '<cut SHA-256>' --receipt '<receipt SHA-256>'
```
