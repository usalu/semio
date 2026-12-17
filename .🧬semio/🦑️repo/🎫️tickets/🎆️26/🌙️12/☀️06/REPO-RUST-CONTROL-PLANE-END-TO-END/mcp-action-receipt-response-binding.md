# Exact Semio receipt responses over native MCP

The Rust MCP runner previously exposed any complete exit-zero JSON object or array as structured data for `cache_status`. An exact request could therefore receive a generic cache report or a receipt for a different action and still be presented to the client as successful.

The local exact-receipt route now binds the task and action key before starting the child. Its response must be a complete, bounded Semio receipt with the exact requested task and key. It reports an MCP tool error for a malformed, unbound, duplicate-member or oversized response, retaining the child's exit code and diagnostic output. A matching `missing` receipt is a valid response. Ordinary cache status uses its existing generic result handling.

The Semio engine schema now defines the closed receipt report next to its request contract. The production decoder and its neutral vectors are under the native MCP build runner.

| Evidence | Repo run |
| --- | --- |
| Actual Rust receipt decoder linked with authenticated dependencies, both focused tests passed | `20261217T040616018Z-37594-mfmv7q` |
| Independent Python duplicate-member parsing and Ajv validation matched all 14 neutral outcomes | `20261217T040616018Z-37594-mfmv7q` |

The proof exercised the production decoder and request binding function inside a small linked harness. The full MCP runner and the installed stdio exchange remain unverified for this change. The installed connection still exposes the older argument catalogue described in the [native receipt routing repair](native-mcp-receipt-routing-repair.md).
