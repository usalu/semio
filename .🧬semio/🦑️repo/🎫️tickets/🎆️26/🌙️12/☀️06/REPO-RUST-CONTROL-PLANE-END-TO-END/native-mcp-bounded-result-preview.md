# Native MCP Bounded Result Preview

The native MCP build runner allocated a full compact JSON string to measure each structured report, then allocated a full pretty-printed copy to display only the text preview. In `🔌️mcp/🔨️build-runner`, the result format now counts exact compact encoding bytes without allocating that string on ordinary routed tools. A task plan keeps its one compact encoding for the existing validation call. Preview rendering stops at the byte limit before keeping the last complete UTF-8 character. Structured results also bypass unused stdout text conversion.

The response carries the same structured data, exact omission count, human-readable preview and captured stderr. The existing dispatch, output custody and cancellation checks continue to serve the request.

Repo capacity run `20261217T044446904Z-76342-rg7jj7` exited 0 after a 384 MB reservation. The Rust fixture checked five language-neutral cases in `result-preview.json` against `result_preview.rs`, including zero budget, a complete report, compact byte counts for escaped data, and truncation inside and after a multibyte character. Python JSON independently produced the expected byte count and prefix for all five. The same run linked current native MCP source against authenticated retained dependencies and passed the stdio remote-cache status regression, including Ajv checks of the request and structured report.

The proof uses the ticket's `remote-cache-status-mcp-proof.py --check-preview` option. It does not publish an installed generation or measure end-to-end latency.
