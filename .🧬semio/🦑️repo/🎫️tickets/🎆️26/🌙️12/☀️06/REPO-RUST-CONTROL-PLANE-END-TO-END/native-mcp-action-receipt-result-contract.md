# Native MCP exact action-receipt results

The previous runner refused untrustworthy cache receipts using one generic error. It also refused a valid receipt padded beyond the inline cap even when the compact result fit. Run `20261217T072902945Z-5265-56vgua` reproduced 13 mismatches over the actual stdio tool path.

The native MCP runner now shares bounded decoding with the remote-cache status path and uses the authored Semio ActionReceiptReport schema. A schema-valid receipt for another task or action key returns `output-identity-mismatch`. Malformed or incomplete responses yield distinct result codes. The child exit is preserved, and malformed bytes are suppressed from successful-exit previews. A valid exact `missing` receipt succeeds. The cap applies to compact structured data, and the runner checks cancellation during validation. Tool discovery advertises the identity diagnostic for the local cache status command.

All 16 exact receipt exchanges passed at 384 MB in `20261217T073019810Z-6508-2c2l2w`. Ajv checked the closed authored report and emitted envelope, and independently matched task and key. Three focused Rust tests and 14 Python/Ajv cases passed in `20261217T073019810Z-6510-ilejb8`, including cancellation and the inline budget. All 12 neighboring remote-cache status wire cases passed after extracting the common decoder in `20261217T073019810Z-6509-lkf1ve`.

The tests link current MCP Rust source against authenticated retained dependencies. The stdio proof injects a fixture process. The installed binary, ordinary backend usage reports, and cross-platform runtime coverage remain open.
