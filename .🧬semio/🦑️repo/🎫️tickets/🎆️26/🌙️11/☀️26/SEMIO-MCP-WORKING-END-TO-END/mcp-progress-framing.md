# MCP Child Diagnostic Framing

`runMcpRepoChildV1` in the MCP binary module consumed both child streams through `readline`, which accumulated unbounded records. The shared process bounded line reader rejects oversized and unterminated records, so it cannot preserve diagnostics and stream completion. The transport now retains at most 8192 raw bytes per stream and drains the rest of each record, marking truncated output. It handles CR, LF, CRLF, split UTF-8 and unterminated final records. Child cancellation and stdout protocol ownership are unchanged.

The focused pinned Bun test uses a neutral JSON fixture and SQLite as an independent truncation oracle. It passed; the broader staging suite was interrupted during startup to avoid competing with active native work.
