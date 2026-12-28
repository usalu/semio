# IFC4x3 retained natural decoder: design and verification

## Actual route

Ifc4x3AnyEditor admits build_buffered_natural_decode with decode_natural_file. BufferedNaturalDecodeCursor advances a byte counter under fuel but performs no parse during those turns; once the counter reaches source length it calls parse_ifc4x3_step synchronously, including when that turn has just exhausted fuel. Cancellation cannot interrupt that call. Its progress is therefore a source counter, not completed parse work.

The shared Rust Part21 lexer/parser is stack-based. The current IFC record framing copies a record into a synthetic document, calls parse_part21 once per entire record, then scans original offsets and eventually validates the whole graph. Records can be up to 8 MiB. SourceWalk callbacks and the paid native-step reader's NativeDecodeControl checkpoints can refuse/cancel but unwind rather than suspend their call stacks. Neither can become a bounded decoder by returning Yield around the existing function. The paid reader is closer to a single source graph and direct offsets but parse::receive, its census, lexical loops, recursive list traversal and identity checks must be continuation state.

## Owner structure

Keep a private controlled cursor owning exactly one original byte source (or paged source), and an unpublished IfcSnapshot plus typed lex/parse continuation. The phases must include incremental UTF-8 lexical decoding (including doubled quote, comments, print and PAGE/Unicode escapes), header grammar, entities and nested list frames, original byte origins, unique-ID and reference verification, and terminal publication. Retain the current token position, partial numeric/string escape and aggregate stacks across turns; bound a single advance by both fuel and the five-axis retained grant. A cancellation or refused grant leaves no published snapshot and transfers every partially owned allocation to the original retirement owner. Use native-step-read's per-effect admissions and original-offset errors as semantics, but convert loops and local parser frames to state rather than wrapping parse::receive. Incremental identity verification needs a paid retained index and resumable insertion/checks; an unbounded sort at completion would repeat the defect. Source storage, token buffers, vectors and retired graph fragments require original paid allocation and stepped closing.

Do not require a separate complete TXT snapshot, joined source, synthetic per-record document, or a full duplicate graph. The existing editor decode admission must move original source into the controlled owner under its construction grant; paged entry and close are separate explicit ownership cases. Keep synchronous parsing for separately declared cold composition only.

## Runnable existing verification and missing acceptance laws

The following repo-owned exact Rust tests currently exercise the actual paid receiving path, not the editor owner:

`repo test-rust -- 'semio-s-artifact-stdio-ifc4x3-step::reading::tests::actual_original_step_receiver_preserves_complete_literal_graph'`

`repo test-rust -- 'semio-s-artifact-stdio-ifc4x3-step::reading::tests::original_step_heap_receipts_and_completed_cancellation_prefixes_share_one_recipient'`

`repo test-rust -- 'semio-s-artifact-stdio-ifc4x3-step::reading::tests::original_step_reader_checks_the_46_pinned_official_sources'`

The final test compares every accepted graph with the current parser and independent IfcOpenShell entity counts. Existing language-neutral lexical cases in io/🧪️tests/control-cases.json and the Part21 alphabet cases cover ignored controls and escaped text. These tests are runnable but do not establish resumability or editor integration.

For the new owner add hosted OriginalWorkFixture tests at the real editor entry: admit original bytes with denied and granted construction axes; run a many-record input at one-unit and small grants and assert completed decoded items grow before the final source byte is consumed, every turn respects its actual grant and at least one internal record spans turns; cancel during token text, nested aggregates, graph identity checks and after partial publication preparation, and drain retirement until empty while checking physical allocation receipts; compare final IFC graph, exact errors and UTF-8 byte offsets to the paid receiver and the 46 IfcOpenShell-backed fixtures. Include a single long string/escape and long reference graph to disallow whole-record or whole-graph synchronous fallback. Exercise denied capacity/release/depth grants and paged source closure. Test should execute actual decoded work, not only count source bytes, and must verify no output reaches the document on cancellation.

No production implementation or new owner test has been claimed: the current pieces do not contain a resumable parser. A fresh repo test-rust request for the first two selectors remained pending and was cancelled without a result.

## Outer owner and nested custody findings

The editor's NaturalFileDecodeCursor itself can retain a producer across StepContext turns. The framework's OriginalNativeDecodeSource provides a legitimate authority bridge: admit_step retains the caller's original Source loan and construction/work recipients; receive_step lends a NativeDecodeControl and actual grant per turn; close_step retires the original source and recipient. This makes a top-level owner possible in principle without weakening a parent.

The existing TxtIntoIfc4x3Native path is different: IoRunControl::receive_nested passes a NativeSnapshotDecodeOwner with a parent pending slot, and receive_with explicitly selects resumable only when parent.is_none(). That nested frame cannot be parked by toggling resumable; its parent owns its retirement. drive_cursor is also a within-grant driver, not a nested parking mechanism. Preserve this guard.

The outstanding input capability is concrete: NaturalFileDecodeOwner receives the original Vec<u8> or a paged byte source, while the paid Lexer::raw/byte require TxtSnapshot line storage and its existing TXT natural decoder is private to the TXT editor. An outer owner must either expose an independently paid resumable TXT receiving owner and maintain its exact lifecycle, or refactor the one paid lexer to a source-neutral borrowed byte interface whose TXT and natural-file adapters preserve original byte offsets. It must not synthesize a source, duplicate the graph, or create a separate lexical grammar. Only after that original input capability and producer retirement are wired can a hosted lexical continuation test demonstrate the actual editor owner; a standalone test-created source owner would not prove the real file-open path. No unintegrated receiver or parent-guard change was added.

## Shared lexical byte-source seam

The paid lexer now consumes a single private StepSource interface. The original TxtSnapshot adapter retains its previous line-ending and byte-position behavior; OriginalUtf8 borrows already validated &str bytes directly and tracks the original byte offset, without constructing TXT lines or introducing a second lexer. Every source byte still uses Lexer::byte and its paid Port effect. The language-neutral lexical-source-cases.json and Rust test compare token kind, start/end byte offsets, length and id from both sources, including escaped strings, ignored controls and CRLF. Rust tests were not run while the release owns native capacity.

This seam is not yet a registered editor decoder. Constructing &str from raw natural bytes requires an incremental UTF-8 validation state, and the complete token grammar/graph still needs retained phases and funded retirement under OriginalNativeDecodeSource. The real editor owner has not been exercised and the old nested parent guard is unchanged.

The lexical vectors also pin expected kind, start/end UTF-8 byte offsets, decoded length and reference ID. An independent lodash/regular-expression normalized-source oracle passed all four cases via repo tools exec --light bun (receipt 20261227T033818639Z-23689-kkgd4m). This verifies vector expectations, not the unrun Rust adapter parity test.
