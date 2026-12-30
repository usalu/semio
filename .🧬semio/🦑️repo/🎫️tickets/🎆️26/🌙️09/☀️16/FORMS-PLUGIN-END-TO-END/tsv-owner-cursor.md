# TSV owner cursor

The TSV snapshot owner now supplies a resumable cursor over immutable UTF-8 input. It first detects the file-wide line-ending choice, including CRLF across grant boundaries, and then scans tabs and the chosen separator. Each grant accounts for inspected bytes and cursor transitions; it emits one field span, row boundary, or final line-ending/trailing-terminator record, without allocating or copying field contents. A retained consumer must budget span materialization and row/merge work separately. The source may be borrowed or held by Arc<str>; progress exposes detection, parsing and completion. Stopping or dropping the cursor cancels the scan. Existing decode_tsv drives the same cursor synchronously and builds its existing snapshot type.

The TSV owner contains a TypeScript byte-scanner twin and language-neutral vectors for empty/blank rows, trailing empty fields, BOM and Unicode, lone CR, literal quotes, mixed CRLF and LF, plus 1, 2, 3, 7 and 64 unit grants. d3-dsv is an independent oracle on the grammar-compatible cases; Rust tests additionally use the existing csv test dependency where compatible. A 150 KB UTF-8 field checks progress and cancellation; an exhaustive TypeScript test compares all 1,365 short strings over a/tab/CR/LF with the original split rule.

- Test-first red: 20261226T201936575Z-62924-01fhsu.
- TypeScript cursor tests: 20261226T202340808Z-1678-xhloqt (4 passed, 19,892 assertions).
- Focused TypeScript check: 20261226T202359682Z-4611-meh6mc passed.
- Rust source and native test syntax: 20261226T202308031Z-96169-1i16va passed tree-sitter.
- Native compile and tests remain unrun under the release capacity gate. No retained Forms import runtime was changed.
