# Paged Part21 Lexical Contract

Private canonical 1205 index SHA-256: 9e6383afcfd5beb692d2f9c1032164a5d070c9ffea6aa5251012cec5fe188c62. No product owner has been modified.

The shared Part21 lexer-and-parse module owns a private Lexer over a complete borrowed str. Its peek_at uses character iteration, skip_ws_and_comments scans until closing delimiter, read_string/read_escape produce owned strings (including doubled quote, X2/X4, alphabet and print directives), and read_number/read_enum/read_binary build whole values. parse_part21 and parse_part21_with_comments consume a complete document and return a Part21Document. The exported alphabet-character helper and existing exact string/number semantics are useful references; the cursor is neither exposed nor resumable at page boundaries. The Part21ValueReceiver consumes already typed NativeValueSource, not Part21 bytes. The UTF-8 TXT natural-file decoder provides an ownership and paged-input pattern, not an IFC lexer.

part21-paged-lexical.vectors.json is a language-neutral draft contract for lexical tokens, every byte split, single-byte pages, explicit EOF, denial, cancellation and source substitution. Its eight valid lexical fragments and four truncated inputs are test targets, not evidence that a scanner passes. verify-part21-paged-lexical.py independently parses its complete 329-byte IFC4 document with IfcOpenShell and checks schema, source order, real exponent, doubled quote, and Unicode escape. It also checks page reassembly; this is not a scanner execution test. No build was run. The new scanner must still implement and execute the budget, denial, retirement and source-authentication laws against these vectors.


## Initial raw-range scanner donor

The private donor part21-paged-scanner.rs hashes to ff80f0539e36e8312b16d78e4ecf5461005f32dfbe90f35ad86e2f21d8b8a746. The paired test donor hashes to 13941e4cd8f05499938dc2cac6b8dca819f15bd64e162c846e8ba2c782e2dd29. Both parse under rustfmt, but neither has been typechecked or executed. The scanner records raw byte ranges, not semantic values, and maintains bounded fixed state under an OriginalSourceBinding. It consumes one byte or emits one token in each funded turn and retains no source payload.

This remains an unmounted candidate against canonical 1207 (83fceec87d0af365c3dc226e3bfca3887e1154d340bcdfb5bc9711ed874ac0d7). The binding does not authenticate a caller-provided byte; a private page feeder must verify actual original owner and exact offset. The draft does not validate numeric semantics or UTF-8, decode escapes, accept binary print directives, or implement its paid retirement. The fixture donor tests split points, denied items and truncated tokens, but cancellation and foreign-source laws still require integration. No build was run.


## Authenticated feeder candidate

The private donor inventory part21-paged-scanner-private-manifest.json has SHA-256 86907ab90a70f6a569ecd5c6d3e01cc3778cbb69e10d225d9d4efed5c6f3c320. It is an inventory of donor files, not a mounted overlay. Raw token kind names do not assert numeric, Unicode or string validity. The scanner has a paid fixed-frame close and the fixture donor specifies source substitution, cancellation, denial and explicit EOF tests.

The candidate feeder takes the real NaturalPagedRead owner, obtains one byte in fixed scratch under its original binding, and checks its frontier against the scanner before consumption. Its close path returns the same paged source and retires the scanner and fixed frames; a separate fixture donor checks source pointer identity after cancellation. None of these Rust donors has been typechecked or executed. The IFC4 editor source preimage is not in the 1207 canonical inventory, so no exact mounted overlay is asserted. The current scanner still rejects Part21 print directives in binary values and lacks semantic validation and a complete document parser.


## Private module candidate

Canonical 1216 SHA-256 296479f4856dff14c8409e3a02562cb130021f41f6373858f2a2d7a8c3b51113. The live IFC4 editor root supplemental preimage SHA-256 is d634e0ad70f2bf213e0e81441efabd08fafa662ed188acb14dc7784196653aa6; the preimages manifest SHA-256 is e5ab8aeda8aed5567be86e1a70460a9cef8926ee5cbdcdac30c1dd676e4811d3. The private update manifest is af85edb5c706deb45bdca7783aef58734ef33bb9ba6f36f7937c50e2c11c3d73.

This only declares a private lexical module and its authenticated page owner, fixture sources and vectors; no partial decoder is registered. Rustfmt parsed the postimages. The crate already declares the direct job, value and serde dependencies; testkit is available through the existing artifact-app-testing dependency. No compile or test execution was performed.


## Raw token payload receiver

NaturalPagedRead advances only forward, with a full rewind to zero; source ranges alone cannot recover prior token bytes. On canonical 1220 the private candidate house-ifc4-paid-raw-token-receiver-delta has update manifest SHA-256 517b343e65fe0273efc28a2956fb42484657b3cf0277f0da0ab069a5d7e7a8b9. Its fixed-capacity owner stores at most 4096 raw token bytes, consumes one funded byte per turn, enforces sequential offsets and an exact non-punctuation scanner range, lends sealed bytes and supports paid cancellation close. This deliberately fails closed on longer tokens. The fixture donor covers every byte split, denied retained item, overflow and cancellation.

The owner is not yet attached to the authenticated feeder. That integration must capture relevant bytes before advancing the scanner, while holding the current source lookahead across any denied turn; it must never accept unauthenticated arbitrary byte calls. UTF-8, numeric and escape interpretation and the complete Part21 grammar remain separate. Rustfmt parsed the candidate; typecheck and fixture execution have not been performed.


## Paged feeder token transaction

On canonical 1222, private candidate house-ifc4-paged-token-feeder-transaction-delta has manifest SHA-256 4c36b3086df59356219f3e53fe454a9e1a18a477aacd55cbcab1a496a18aec19. The feeder reads the exact NaturalPagedRead source byte, retains one lookahead, and appends a token byte in its own funded turn before scanner advancement. The receiver end offset distinguishes a captured byte from one still needing capture. The emitted token is held pending until its matching receiver has sealed; the consumer borrows its raw bytes, then paid release retires the receiver and clears the token. Cancellation retires any partially captured token before returning the original page owner. The staged feeder fixes a 1024-byte token cap and fails closed on longer tokens.

A Rust fixture source places a quoted token across the 4096-byte PagedBytes page boundary, tests denied-item turns and verifies the retained raw token. The fixture and all postimages parse with rustfmt but have not been typechecked or executed. The scanner emission receipt is moved into the feeder pending slot in the same turn; its exact item/copy accounting requires runtime verification. Numeric/UTF-8 semantics and the full Part21 grammar are not implemented and no natural-file decoder is registered.


## Authenticated scalar intake

On canonical 1228 the private scalar stage manifest SHA-256 is 6e23ca444c8bb86736784a7032b31c27b9084b383d5ce5e5574b7a86ceff661a. Its required paid-work-order successor is 508c59eb3d607106ba5c8ad8c59db4ca9b81b1a40e449468cf0604cf86f8193b. The owner validates one authenticated pending token byte per turn, handling unset, derived, checked u64 references, checked i64 integers, exact decimal sign and source digit ranges with checked i32 exponent, and enumeration ranges. Decimal coefficient ownership and string, binary, aggregate and document construction are not implemented.

Language-neutral vectors include signed integer and exponent boundaries, malformed syntax, reference overflow and enumeration. verify-part21-scalar.py independently validates the vectors using Python integers and Decimal, and IfcOpenShell accepts a complete IFC4 document containing a real, reference and unset value. The Rust fixture uses the actual paged feeder and denied grants but has not been run or typechecked. Rustfmt parsed the staged source and successor.


## Authenticated text ownership

The canonical 1232 private text-intake candidate has manifest SHA-256 a0cb70eb7ae6ea75ec401cdb330ef7448af0c3d5e3bce753120dae12151a9dbf. It borrows the pending authenticated token, allocates a funded RetainedUtf8Buffer bounded by raw token length, decodes a bounded character group and appends it in separate paid turns, and exposes a paid owned String transfer with controlled close. It handles doubled apostrophes, escaped backslash, X-byte, X2/X4 including UTF-16 surrogate pairs, P/S alphabet lookup through the shared Part21 helper, print directives between groups, enum/name and validated uppercase binary. Print directives interleaved within a single hexadecimal group and shift payloads that the current scanner misidentifies as quotes remain unsupported; the feeder token capacity remains 1024 bytes.

The language-neutral vectors and verify-part21-text.py independently validate doubled apostrophe, X2 BMP, X4 emoji and escaped backslash through IfcOpenShell. IfcOpenShell returns an empty value for the X2 UTF-16 surrogate-pair case, while the repository Part21 lexer explicitly combines it to the supplementary character; this discrepancy is recorded rather than claimed as parity. Rust fixture source includes denied turns and controlled close, but actual fixture execution, owned String take accounting and compilation remain unverified.


## Owned IFC leaf values

The canonical 1240 private leaf-value candidate has manifest SHA-256 31f6e5a100c32ca7de977e417b641a1a3127b98cf72e543b6cf6e9dec4151761. Authenticated unset, derived, integer and reference values pass through the existing fixed IFC receiver. Finite reals are parsed from the retained validated token under the existing 384 coefficient-digit and 45-work law, with an explicit 400-byte raw limit; nonfinite and longer values fail closed. Authenticated decoded String, Enum and Binary transfer their funded String directly into IfcValue under an adjusted receipt. The Rust fixture sources exercise denial, output variants and controlled value retirement, but have not been typechecked or executed.

IfcOpenShell and Python finite binary64 results agree bitwise for five independent complete IFC4 examples, including negative zero and a 301-digit coefficient; this does not establish a Rust runtime test. For aggregates, the existing Ifc4AggregateReceiver supports source-scoped exact extents of 1–1024 children with funded reserve, single-child pushes and controlled close; empty aggregate uses the fixed leaf. A full grammar still requires independently authenticated per-list extent preflight, depth bounds and stack ownership.


## Argument-list extent census

The private canonical 1246 candidate house-ifc4-paid-argument-list-extents-delta has manifest SHA-256 6fa091950a06971652a3853ea58306da7ae2c6f0ac4375f993d05ebf6d6f4b75. It invokes the list ledger on every authentic pending feeder token before the existing envelope pass can release that token. It records preorder opening offset, closing offset and direct child count using funded PagedList reservation/append, a fixed 64-level stack, and a pre-funded indexed completion path. It validates separators and typed argument wrappers. Complex instance outer groups following equals-open fail closed.

The independent verify-stdio-paged-list-extents.py parses the complete fixture with IfcOpenShell and confirms 11 counts and exact byte offsets, including one list crossing byte 4096. The staged Rust fixture asserts those records against the actual NaturalPagedRead source, but it has not been typechecked or executed. The known feeder raw-token limit still prevents claiming full House support. PagedList work, receipt accounting, close behavior and pending-token replay need runtime verification.


## Authenticated list replay candidate

The completed extent owns the list ledger while its feeder retires the first cursor and returns the same controlled page owner. The new reader and feeder reopen that owner, and each pending opening token may claim only the next ledger entry with the same byte offset. The borrower locks the feeder until the claim is committed; completion additionally requires that every entry was claimed and the authenticated feeder reached EOF. Controlled retirement covers the source in each transfer stage. The candidate test adds denied-grant retry, every first fixture list entry across the page boundary, and source pointer identity after replay. Rustfmt parsed the candidate and test; no Rust compilation was run. The actual scalar/aggregate parser and receiver integration remain future work; the count is a private authorization, not evidence that an aggregate was allocated.


## Semantic replay receiver seam

The draft aggregate bridge binds the current opening token to the next recorded extent and reserves its `Ifc4AggregateReceiver` before committing that claim. The typed-value and entity receivers likewise own their partially filled children and require controlled closure. The draft is deliberately not staged as a canonical delta: committing the extent consumes the sole retained-item grant while also requiring a durable consumer phase transition; aggregate `take` has the analogous caller-phase boundary. A funded atomic caller-phase extension or a separately observable durable receipt is required. The opening and closing token alone do not validate comma grammar or authorized children; a subsequent semantic state machine must enforce both. Snapshot publication remains out of scope. Rustfmt parsed the sketch; no typecheck or execution was run.


## Record grammar and aggregate bridge

The private grammar emits acknowledged events from authenticated pending tokens for one simple IFC instance. It checks nesting and separators, rejects complex instances and depth greater than 64, and has JSON vectors for simple/nested records and malformed separators. IfcOpenShell independently accepted both complete documents and verified the expected classes, values, and authored IDs. The staged Rust fixture has only been syntax checked. The aggregate bridge reserves the existing receiver before committing the exact source-opening claim and requires the recorded source-closing token before transfer. Its fixture covers a real empty header aggregate. Semantic composition of leaf values, nested aggregates, typed wrappers and final entity publication remains incomplete. The aggregate receiver uses a contiguous vector and may need a higher allocation grant or a paged design for the 908-element House list.


## Semantic event composition

The staged scalar owner accepts only an authenticated pending scalar event, transfers through the existing numeric or text owner, and acknowledges the event in a separate funded turn. The typed owner decodes and transfers an authored name to `Ifc4TypedReceiver`, then accepts a completed aggregate at the matching typed closing event. The private fixture extends the retained document through the first point and the second record’s escaped `IFCLABEL` child. These fixtures passed Rustfmt parsing only; neither compilation nor execution has been performed. The typed owner currently trusts its private caller to supply the aggregate issued by the matching list bridge; that association must be enforced by the final orchestrator or embedded in the typed owner before exposing this boundary. Whole-record entity publication remains unfinished.

The later private typed-binding correction calls the aggregate owner’s authenticated `take` from the typed consumer itself. Its intermediate children slot remains an exclusive private caller-owned slot across turns; this must remain enforced by the final orchestrator.


## Whole-record entity receiver

The private entity owner binds the original sparse reference and class-name events to an `Ifc4EntityReceiver`, moves children from the authenticated root aggregate, and withholds the entity until its exact semicolon is acknowledged. The fixture assembles the actual first Cartesian point through the two nested aggregate owners and checks the authored ID, name, and coordinates. A follow-on assertion checks that no entity is available after the root closing parenthesis and before the semicolon. Rustfmt parsed the sources and fixture; no compile or test execution was performed. Snapshot insertion and whole-file grammar orchestration remain outstanding.


## Snapshot row handoff

The private handoff reserves the real IFC4 snapshot row receiver using the completed envelope count, obtains the entity exclusively from its semicolon-gated semantic owner, and transfers it at the next ordinal. The fixture checks the first source-derived point’s ID, name and coordinates before moving it into that receiver. Cancellation retires both an incomplete row and partial snapshot. The current snapshot lane is intentionally incomplete: its borrowed owners must remain the same throughout the operation, source-authenticated IFC4 schema and header intake are not yet wired, and the final EOF and complete-snapshot publication are not implemented. The contiguous 6052-row reservation is also unverified under the one-item 4096-byte fixture capacity grant. Sources and fixture passed Rustfmt parsing only; they were not compiled or run.


## Header and registered schema transfer

The private header owner receives three original record argument aggregates in order, validates their exact source-owned names and requires the third record to be exactly `FILE_SCHEMA(('IFC4'))`. The candidate separately builds the registered `stdio.ifc` snapshot identifier with a paid buffer, then moves that identifier and the retained header into the actual snapshot receiver. The fixture is staged across all three source headers and the first entity. Rustfmt parsed the sources and fixture only; no compile or execution was performed. Other IFC schema declarations intentionally fail closed. General whole-file orchestration and final snapshot publication are still unfinished.


## Whole-file event dispatcher

The private dispatcher replays the authenticated source through the original grammar and yields one header or entity event until the consumer acknowledges that event. It validates envelope markers, checks the first-pass record count and three header records, and seals only after all list extents and EOF are consumed. Its staged fixture drives the page-crossing two-row document through the actual paged feeder and checks three headers, two entities and eleven list openings. Rustfmt parsed the dispatcher and fixture; they were not compiled or run. The dispatcher alone does not materialize values or a snapshot: semantic event consumers and a bounded nested-owner stack still need to be composed into the production path.


## Bounded FILE_SCHEMA event driver

The private two-frame schema-record driver composes the existing original aggregate and scalar owners and the real header receiver for the exact `FILE_SCHEMA(('IFC4'))` shape. It retains and closes each source-bound frame and fails closed on other event shapes. The updated original-file fixture stages use of this driver instead of manual schema assembly. The caller must keep lending each event until the driver reports completion. Rustfmt parsed the candidate and fixture; they were not compiled or run. General nested storage and production whole-file decoding remain unfinished.

The schema-driver follow-on latches the exact authenticated event across its multi-turn owner operations and adds a staged substituted-event rejection fixture. The general nested stack and complete file consumer remain separate. The follow-on was syntax checked only.


## Paged nested ownership

The private aggregate frame stack uses paid `PagedList` reservation and tail operations for up to 64 original openings. It explicitly drains live aggregate and typed owners through their source operation before retiring the empty paged backing; direct retirement of a live frame is refused. The semantic-close successor requires the exact acknowledged source close and transferred aggregate receipt before normal popping. The typed successor associates a typed wrapper with the exact source name preceding its opening and requires both typed and aggregate transfers before popping. Staged fixtures cover the two-level first header and the actual typed `IFCLABEL` entity. Rustfmt parsed the candidates and fixtures; no compilation, execution, or physical page-size measurement was performed. A general whole-file semantic consumer remains unfinished.


## Nested semantic event consumer

The private nested consumer latches each authenticated grammar event until the existing scalar, typed, aggregate and paged-frame owners have finished their paid transition. It transfers each completed non-root child into its actual parent after the close receipt and frame pop. The staged actual-source fixture covers the second property entity’s four arguments, including an escaped typed `IFCLABEL`, and rejects a substituted event. Root header and entity publication remain delegated to their existing owners; the general whole-file loop and final snapshot publication are not yet wired. Rustfmt parsed the candidate and fixture; no compilation or execution was performed.


## Whole-file semantic reader candidate

The private owning reader composes original preflight and replay, envelope dispatch, source header and schema intake, nested semantic frames, sequential entity receipts and the IFC4 snapshot receiver. Snapshot transfer is gated on the completed source replay and all header/row receipts. Its staged canary uses the existing page-crossing document through this one reader and checks both source-derived entities and returned original page identity. The fixture uses one retained item, 64 work units and 65536-byte copy/capacity grants; neither the reader’s physical inline size nor the House snapshot’s contiguous row allocation has been verified against a 4096-byte grant. Rustfmt parsed the candidate and fixture; no compilation or test execution was performed. The decoder remains private and unregistered.


## House-size paged row custody

The private row receiver incrementally reserves paged backing, admits one source-authenticated IFC entity at the next ordinal, and lends indexed rows under the original operation. Its language-agnostic vector preserves the 6052 IDs in the exact captured Part21 text order; IfcOpenShell independently confirms the ID set and each lookup, but its own iteration order differs and is not the ordering oracle. The staged Rust fixture requests one item, 64 work units and 4096-byte grants for every insertion and lookup. It has only been syntax checked; no Rust test was run.

The registered `Ifc4AnyEditor` still declares `Snapshot = IfcSnapshot`, whose `entities` field is `Vec<IfcEntity>`; its contiguous reservation therefore cannot receive this paged representation under the same capacity award. A real migration must update the registered snapshot type and its value/JSON/retirement contracts, the Part21 conversion functions, and diff/mutation APIs such as `validate_entities_diff(base: &[IfcEntity], ...)`, while preserving authored order and keyed lookup. The private paged custody receiver is not a registered decoder and does not make the shipped path complete.

The follow-on paid ID lookup scans at most one original row per turn and returns the first matching authored ordinal or confirmed absence. It binds the completed receiver by operation and stable owner address; the final owner must keep that address stable during lookup. The staged fixture adds last-row and missing-ID cases under the same 4096-byte grants, but remains uncompiled and unexecuted.
