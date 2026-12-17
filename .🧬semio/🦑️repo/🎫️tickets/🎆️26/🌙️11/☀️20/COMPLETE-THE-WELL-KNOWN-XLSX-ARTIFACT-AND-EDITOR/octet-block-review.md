# Original JSON octet block review

Reviewed the staged `native-json/separate/octet-bridge/original-json-octets.rs` and `original-json-value.rs` at the current source cut. No source edits or build were performed.

- `read_block` ties the returned window lifetime to both the original and the caller scratch. Numeric input fills the caller-owned 64-byte scratch; paged input borrows the authenticated original page. `advance_ascii` consumes the window before scratch leaves scope; no scratch reference is retained in state.
- The numeric full 64-byte window quotes 64 bytes plus `ClipboardOctetStep`, `OriginalJsonWindow`, and the local `usize` and `bool` copies. Work is 193 provider units, one wrapper unit, and 65 scan/update units (259 total). The wrapper reborrows the provider grant after reserving its result size. The paged quote delegates its provider read demand and adds the same wrapper/local charges. Scanning reserves 65 work even for a shorter page and performs only its actual length plus one.
- A quote, backslash, control byte, non-ASCII byte, or end at the first position gives zero prefix, charges the window and update, clears `scan_ascii`, and returns progress. The next turn reaches the normal character cursor; it cannot loop on the same zero prefix. Insufficient block funding falls through to that cursor. A pending provider read returns pending progress without changing the offset.
- A closing quote is excluded from the fast prefix and must go through the ordinary character cursor. Once that cursor reports end, the owner closes it, sets `ended`, and separately validates the next delimiter or EOF before `Ready` and span issuance. The fast path does not bypass this post-quote check.

No concrete defect found in this narrow review. Native compilation and execution were not attempted.
