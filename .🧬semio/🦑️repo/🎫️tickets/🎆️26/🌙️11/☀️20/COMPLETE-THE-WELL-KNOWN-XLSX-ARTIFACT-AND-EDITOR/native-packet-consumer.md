# Native Packet Consumer Cut

`🗑️generated/native-json/native-consumer-cut.tar.gz` has SHA-256 `51792465155d74012a5250a09cf43fb029d0ae3c9bf89bb84fb0d89b9d0ce7ef`. The staged consumer binds the immutable decoded packet and original bytes to the issuing original-source turn, reproduces native anchor arithmetic, exposes the target worksheet ordinal, and selects incoming arrays before scalar cells. It consults the packet’s sealed coverage bitmap by packed cell ordinal and skips array-covered cells. Each array formula and formula cell is explicitly issued as a relocation request, including zero displacement; literal values remain typed borrows. One selection remains held until paid acknowledgement or cancellation.

The held selection records the cursor address, so the joining job must place the consumer at a stable funded address before issuing selections. Acknowledgement only returns the cursor’s selection; the joining job must require an accepted relocation and typed command-planner receipt before acknowledging. The cut does not itself relocate formulas, resolve the target worksheet, author mutations, or bind an accepted planner receipt.

`native-consumer-law.py` passed twelve placement cases and independently checked formula shifts with openpyxl. The staged Rust law tests placement and requires formula relocation even at zero displacement, but has not compiled or run. The native packet decoder, occupancy proof and this consumer are not mounted; no production files were changed.


## Single-reference retained relocation candidate

`🗑️generated/native-json/native-single-reference.rs` binds a live immutable `NativeSelection` borrow and its issuer, exact original formula pointer, length and displacement. It consumes one byte or one parser transition per paid work turn and performs a fixed-size final render with 32 work units; result remains unavailable until complete. It accepts a complete ASCII cell reference, including absolute axes and invalid/out-of-grid references yielding `#REF!`. Other expression shapes are explicitly unsupported and must not be published. The fixed output is returned with paid retirement. No full formula is copied or scanned synchronously.

The reader currently uses the selection's contiguous `&str`; its one-byte access is isolated in `advance` for future replacement by a source-authenticated paged reader. This candidate does not factor or reuse the general `SharedExpressionWork` lexer; that implementation is currently coupled to `SharedMasterWork` and worksheet source. It cannot cover arbitrary packet formulas or command publication yet. The code is uncompiled and unmounted. `native-reference-law.json` is the neutral corpus; `native-reference-law.py` checks eight applicable cases against openpyxl, which passed. That check validates the expected cases, not the uncompiled Rust candidate. The remaining cases represent canonical behavior or grid limits where openpyxl differs.


## General expression factoring boundary

`🗑️generated/native-json/native-formula-reader.rs` is an uncompiled, unmounted native source adapter: it borrows the exact held typed selection, binds the original issuer, source pointer and length, and pays each byte read separately. `FormulaRead::Pending`, `Byte`, and `End` distinguish denial from EOF, and arbitrary lexer-owned offsets allow separate primary and qualifier-lookahead cursors. The present string access is constant-time; a paged decoded-string source must retain its exact packet/selection ownership and charge its actual page lookup and source depth in place of that operation. It must not manufacture a contiguous string or use a bare pointer as the sole lifetime authority.

The existing `SharedExpressionWork` is the candidate tokenizer to factor: retain its quote/escaped-quote, nested bracket, identifier, cell-token, row/column-axis, lookahead and held-byte state, and replace only `source_in`, `range_look_in`, and `axis_right_in` revision reads with calls to an authenticated reader. Retain `AxisRange` and `SharedReferenceWork` parse/render arithmetic after separating their worksheet/master custody. A read that returns Pending must leave every cursor and state unchanged. This existing tokenizer is intentionally partial: it may return Unsupported for long tokens, Unicode and bracketed lookahead, and that outcome must never publish a partial formula or silently fall back to unbounded work. Its grammar must be checked against the canonical `translate_formula`, including edge cases where the streamed tokenizer currently refuses input.

For output, retain the tokenized byte until a bounded owned page builder has accepted that exact byte and issued an acknowledgement. Reserve each page under the original retained issuer, account for the actual allocation and append work, and keep the page chain provisional. Completion may transfer the page chain only after source EOF and lexer Complete; Unsupported, cancellation or rejection must retire it page by page on the same issuer. A downstream formula-value author must consume the owned pages directly or use a separately paid conversion; building a contiguous `String` in one turn breaks the bound. The selected original must stay borrowed until the lexer, provisional pages, and any cancellation retirement have finished; acknowledgement of the packet consumer follows the accepted typed command receipt.

The neutral `native-expression-law.json` has nine examples for quoted sheets, escaped apostrophes, strings, mixed absolute references, cell ranges, row and column ranges, and zero displacement. `native-expression-law.py` checks all nine expected results against openpyxl, and passed. This is an oracle for those cases only; no native expression implementation was run and no general translator is claimed complete.


## Retained qualifier lookahead

`🗑️generated/native-json/native-qualifier-lookahead.rs` stages the actual range-qualifier lookahead state machine from `SharedExpressionWork::range_look_in` on the held native source. The first paid read verifies the exact colon, then each turn pays for one byte and its state transition. A denied read makes no state change; the lexer receives Qualifier, Range or Unsupported only when decided. Quoted and doubled apostrophes, unquoted ASCII names, EOF and existing unsupported bracket or non-ASCII lookahead behavior follow the existing streamed tokenizer. The borrowed reader and selection remain held through funded retirement. This state machine is not a full expression lexer and does not produce formula output. Its source is still contiguous and must use the paid paged adapter once available. The Rust candidate remains uncompiled and unmounted.

`native-qualifier-law.json` has nine neutral expectations. `native-qualifier-law.py` checks those expectations with an independent regex and verifies the three valid sheet tokens with openpyxl; all passed. It does not execute the Rust candidate.


## Retained axis range translation

`🗑️generated/native-json/native-axis-range.rs` stages an actual whole-formula row/column axis range branch using the original selected formula reader. It incrementally parses both ends and their absolute markers with checked arithmetic, uses the existing `AxisRange` translation and grid rules, and only returns the fixed result after EOF. Non-axis expressions return Unsupported; shifted or original out-of-grid ends produce `#REF!`. Each read and parser transition is paid; fixed rendering and retirement are paid separately. The source remains borrowed, and cancellation must retire the parser before the source. It is not a general expression translator or a substitute for paged output. The Rust candidate remains uncompiled and unmounted.

Nine neutral axis expectations in `native-axis-law.json` all passed an independent openpyxl comparison using `native-axis-law.py`; this validates the expectations, not the uncompiled Rust candidate.


## Paged formula source seam

`🗑️generated/native-json/native-formula-reader-paged.rs` stages the proposed `PacketText::{Short,Paged}` typed source directly under the original immutable `NativeSelection`. It selects the small direct byte lane or borrows a one-byte paid `PagedText::read_window`, with no flattening. `read_demand` includes the actual paged path depth and work plus its own result work; Pending and EOF are distinct. Source identity, issuer, offsets and displacement remain tied to the selection borrow. `native-qualifier-lookahead-paged.rs` updates the lookahead to admit the actual dynamic read demand before advancing.

This isolated cut targets the packet semantic owner switch in progress and assumes the packet text enum, selection types and exported `PagedTextReadWindow` described by that switch. It has not been compiled, mounted, or joined to the packet decoder. `native-paged-formula-law.py` reconstructed the neutral source bytes across 94 page partitions; this exercises the reference partition scenarios only, not the Rust reader or its custody proofs. Existing independent qualifier expectations remain in the qualifier law.


## Segmented packet consumer

`🗑️generated/native-json/segmented/native-consumer.rs` adapts the ordered original-source-bound consumer to the actual segmented `PacketValue` and `PacketText` types. Literal selection borrows the exact packet value, while array and scalar formula selection borrows the exact `PacketText`; placement, coverage membership and ordered selection remain the same. The updated Rust neutral law and its JSON fixture are staged alongside the code. The matching segmented `native-formula-reader.rs` and `native-qualifier-lookahead.rs` expect `PagedTextReadWindow` to be exported by Pack. These staged files have not been compiled or mounted. The independent consumer placement/relocation law was rerun and passed 12 cases; it validates the fixture, not the Rust candidate.


## Segmented single-reference and axis branches

`🗑️generated/native-json/segmented/native-single-reference.rs` and `native-axis-range.rs` use the exact selected `NativeFormulaSource` and its dynamic page-path `read_demand`. Each source operation admits the true read work plus a parser transition, handles Pending without changing state, and pays fixed rendering after EOF; the source remains borrowed through funded retirement. These are isolated branches for a complete cell reference or complete axis range, not a general expression translator. Both remain uncompiled and unmounted. Independent reference expectations were rerun: eight single-reference cases, nine axis cases against openpyxl, and 94 neutral page partition reconstructions passed. These checks do not execute the Rust candidates.


## Original paged JSON source

`🗑️generated/native-json/original-paged-byte-source.rs` stages a generic `RetainedCloneRef<PagedList<u8,N>>` original-source lease. Every call reauthenticates the source reference identity, length and source issuer. Each nonterminal window quotes the selected PagedList path and work, then returns only a borrowed suffix of that page; denial returns Pending and carries no cursor mutation. EOF and binding retirement are paid. It does not own, flatten or decode the input, and is not yet attached to the JSON parser. This candidate is uncompiled and unmounted.

The neutral `original-paged-byte-law.json/.py` corpus reconstructed five JSON inputs over 98 page partitions and independently checked decoded strings against SQLite JSON. The test validates reference inputs and expected results, not the staged Rust implementation.


## Paged original JSON character

`🗑️generated/native-json/original-paged-json-character.rs` stages an original-source-bound scalar cursor. It incrementally gathers at most 12 bytes across paid source windows, distinguishes denied reads from EOF, and invokes the existing canonical `borrowed_read_source::json_character` on the fixed scratch after it has enough input. Original offsets are restored on JSON errors; a scalar or terminator remains held until the cursor is retired. The cursor is uncompiled, unmounted, and is not yet attached to the packet decoder or text builder.

The expanded neutral corpus checks JSON escapes, Unicode and surrogate pairs across 154 page partitions against SQLite JSON; the Python test checks the fixture and does not execute this Rust candidate.


## Paged structural lead and header key

`🗑️generated/native-json/original-paged-json-lead.rs` stages paid whitespace and original structural lead recognition. Its privately constructed issued lead borrows the exact source and scanning owner; number and literal leads do not claim their payloads are valid. `original-paged-json-header-key.rs` accepts an issued string opening quote, drives the original paged scalar cursor, and matches the five native header keys using fixed work and no key allocation. It returns an unknown result for other keys and retires a nested scalar before cancellation of its parent. Header grammar, duplicate policy and complete packet decoding are not implemented. Both files are uncompiled and unmounted.

`original-paged-json-key-law.json/.py` checked nine literal, escaped and unknown key expectations across 182 page partitions using SQLite JSON and Python JSON. This checks the neutral corpus, not the staged Rust implementation.


## Paged header object frame

`🗑️generated/native-json/original-paged-json-object.rs` stages the fixed object grammar and last-decoded-key extent ledger. Issued leads include the exact whitespace-scan starting offset; issued completed keys carry their original quote and end. The frame checks source identity and cursor continuity, forbids a trailing comma, and requires a trailing EOF before exposing slots. Duplicate accepted decoded keys replace the earlier extent. Required fields and final semantic types remain for the packet validator.

`original-paged-json-value.rs` initially declared an opaque value receipt without an issuer; the scoped coordinate issuer described below now issues it for verified unsigned integer values only. Accordingly this is not yet a complete usable header parser, and none of these Rust files has been compiled or mounted. The neutral `original-paged-json-object-law.json/.py` corpus passed 182 page-partition expectations against SQLite JSON and Python JSON, including escaped duplicate keys and invalid trailing syntax. That checks the reference expectations, not the Rust candidate.


## Paged unsigned coordinate receipt

`original-paged-json-value.rs` now includes `PagedCoordinateValue`, which borrows a genuine original number lead, reads one paid byte per turn, verifies unsigned JSON integer syntax and the existing seven-digit coordinate limit, and observes an authentic delimiter or EOF without consuming it. Only a completed value can issue an opaque original source extent and its u32. Other number shapes are Unsupported; worksheet bounds and overall semantic validation remain downstream. Paid retirement preserves cancellation custody. Container extent issuers remain missing. This Rust candidate remains uncompiled and unmounted.

`original-paged-coordinate-law.json/.py` checked eight positive, invalid and unsupported numeric cases across 103 page partitions against SQLite JSON and Python JSON; it validates expectations, not the Rust scanner.


## Paged string value receipt

`original-paged-json-value.rs` also stages `PagedStringValue`, which borrows an issued opening quote and repeatedly drives the canonical paged character cursor until the original closing quote. It separately verifies a paid original delimiter or EOF and issues an opaque String extent accepted by the staged object ledger. The original source is held across each scalar and nested cancellation; no whole-string copy is required. Container values and a complete header driver remain outstanding. This Rust candidate is uncompiled and unmounted.

`original-paged-string-value-law.json/.py` checked seven reference string extents and invalid boundary behavior across 205 page partitions with SQLite JSON and Python JSON. This does not execute the Rust candidate.


## Paged nested array frame

`original-paged-json-value.rs` stages `PagedArrayValue`, an original-source array frame that accepts only issued leads and fully verified child value spans. It checks commas, the closing bracket and its following delimiter, and can issue an opaque array span after all child receipts. Nested frames can compose with the staged string and unsigned coordinate issuers; objects, booleans, null and other numbers are Unsupported. The caller must own and retire the frame stack in order and enforce the canonical depth limit; no full nested driver or arbitrary packet-array support exists yet. The Rust candidate remains uncompiled and unmounted.

`original-paged-array-law.json/.py` checked nested and escaped reference arrays across 152 page partitions against SQLite JSON and Python JSON, plus invalid closing syntax. It validates expected extents, not the Rust candidate.


## Original primitive syntax rail

`🗑️generated/native-json/separate/octet-bridge/original-json-primitive.rs` stages a generic source-bound, paid lexer for `true`, `false`, `null` and the complete JSON number grammar, with exact source-bound syntax spans and unconsumed validated separators. The scanner owns no value payload and supports paid cancellation. A number span explicitly means syntax only: the canonical `NumberScan::finish` additionally performs finite binary64 conversion and rejects values such as `1e309`; it must run via a separately funded original-source semantic pass before a number can become a verified value span. This rail is uncompiled, unmounted, and not wired to the object parser.

`primitive-law.json/.py` checked 15 valid and invalid primitive spellings across 160 page partitions against SQLite JSON, Python JSON and an independent number regex. These checks cover syntax expectations, not native execution or finite-number semantics.


## Exact finite-number classification candidate

`🗑️generated/native-json/separate/octet-bridge/original-json-finite-number.rs` stages a fixed-memory, source-bound decimal comparison against the exact binary64 overflow midpoint `2^1024 - 2^970`. It consumes a completed primitive syntax span one authenticated octet per paid turn and does not compute or approximate a floating-point value. Equality is classified non-finite by round-to-nearest-even; only a finite result can issue its opaque finite-number span. The bounded final comparison is separately funded. The candidate is uncompiled, unmounted, and has not been integrated into `IssuedValueSpan`. In particular, differential execution against the existing canonical `NumberScan::finish` long-number normalization remains necessary before asserting implementation equivalence.

`finite-law.json/.py/.js` checked 15 threshold, sign, long-mantissa and exponent examples against exact Python Decimal, Python binary64 and JavaScript binary64, and 3,000 deterministic decimal inputs against an independent exact comparison. These validate the mathematical classification and fixture, not the staged Rust implementation.


## Owned descriptor and bounded custody staging

`🗑️generated/native-json/separate/owned-driver/` contains an isolated copy of the original lead cursor with a one-shot, paid `OwnedLead` detachment. Its private constructor lives with the issuing cursor; the descriptor borrows only the durable source and reauthenticates original identity and issuer, so the lead scanner can retire without a self-reference. The existing borrowed `issued()` path still exists; an integrated driver must choose one ownership path and prevent duplicate semantic acceptance. `original-json-owned-child.rs` demonstrates moving that descriptor into an independently owned child and retiring the nested descriptor first. `original-json-owned-stack.rs` stages paid container-only descriptor custody with a configurable limit at or below canonical `MAX_DEPTH` and resumable LIFO retirement.

This is a custody seam, not a complete grammar automaton: detached key/value receipts, semantic transitions and integration remain outstanding. The candidates remain uncompiled and unmounted. Six neutral depth/LIFO reference cases passed using Python and SQLite JSON; the fixture does not execute Rust.


## Contiguous scanner facade migration preview

`🗑️generated/native-json/separate/facade-span/lexical.patch` stages only the contiguous span lexer and structural grammar modules in the existing Pack JSON facade, with a narrow hidden API on Core's existing `JsonNumberCursor`: `at`, `start`, `position`, `syntax_step`, `finish_work`, and `finish`, plus Clone/Copy. The split between syntax and canonical conversion reuses the existing number engine and its prior work quote. This cut depends on the separately staged Core reexport `read_original_json_character`. `text-followup.patch` optionally moves the contiguous text, nonblank and block decoders after the lexical cut. Both patches together passed read-only `git apply --check` against the live baseline; neither has been applied or compiled.

The local source-line estimates are 358 active facade lines for the lexical cut and 294 additional lines for the optional text cut, plus roughly 12 Core lines; authoritative package accounting is still required. Independent SQLite key/object reference cases were rerun with 182 partitions each; these validate fixtures, not the staged Rust migration.


## Octet block and ASCII fixture

`🗑️generated/native-json/separate/octet-block-test/run-fixture.py` verifies and compiles a tiny isolated Rust test containing extracted current `original_read_demand`, `read_original`, both block-wrapper bodies, and `advance_ascii`. Six tests passed: stop/fallback positions, page and scratch bounds, EOF, exact copy/work/item shortfalls, all grant-predicate axes, direct borrow versus scratch copy, and a deliberately simulated paid child Pending. The retained effects and underlying page/numeric readers are minimal fixture mocks; this is not a workspace build or proof of their actual implementations. The first zero-item mock omitted the real item predicate and produced a false alarm; after matching the full production predicate, zero-item denial passes without mutation.

`ascii-law.json/.py` independently checked 11 stop positions using a byte regex, Python JSON and SQLite JSON. The fixture uses the installed pinned Rust compiler through a ticket-local script launched by `repo`; no Cargo build ran.


## Paid suspended frame stack

`🗑️generated/native-json/separate/owned-scanners/original-json-stack.rs` stages the requested generic stack over the actual `PagedList` interfaces. It binds a durable original source, counts the active root against maximum depth, reserves one page per funded turn, moves exact frame owners into and out of the list, and releases only empty backing pages. It preserves allocation progress on allocation refusal and does not drop live frames or backing. Cancellation must resume/retire each owned frame before releasing backing. The stack is not mounted and has not run in a workspace build.

`stack-fixture.rs` compiles the actual staged stack against explicitly simplified PagedList, source and effect mocks; two tests passed for LIFO handoff, denial, depth, source mismatch, release and partial-allocation receipt. The independent Python/SQLite depth fixture also passed six reference cases. These do not validate production PagedList internals or source custody.


## Original header coordinate extraction

`🗑️generated/native-json/separate/coordinate-extract/header-coordinate.rs` stages a reusable paid reader that borrows the live `OriginalJsonPacketDriver`, requests its opaque last-wins Row or Column field, and rechecks the exact numeric span and original source on each turn. It accepts unsigned decimal integer spelling only, checks accumulation as u64, converts to u32 and applies the live XLSX row or column bound. Its paid close holds the driver until release. It is not mounted.

An isolated Rust fixture compiled the actual reader with simplified driver, source and effect mocks; two tests passed for bounds, numeric forms, source substitution and denial/retirement. Python/SQLite independently checked 13 type and bound expectations. The installed serde_json source was inspected for `-0` behavior, but the cached serde_json libraries are metadata stubs, so no serde executable was run. No Cargo build ran; production authority and integration remain unverified.


## Transient header coordinate reader

`🗑️generated/native-json/separate/coordinate-extract/transient/header-coordinate.rs` ports the coordinate reader to `OriginalJsonTurn`. It owns the opaque Number field receipt issued for the requested Row or Column; no wire, driver borrow or exposed source stamp survives a turn. Each subsequent turn reauthenticates through the same receipt and reads only within its verified span. The transient span APIs staged by the driver owner match these calls.

The actual staged reader compiled in an isolated Rust fixture with simplified turn, receipt and driver mocks; two tests passed for numeric bounds, invalid forms, source/issuer substitution and denied retirement. Production turn authority and workspace integration remain unverified. The earlier independent Python/SQLite coordinate corpus remains applicable; serde was not executed.


## Original sequence entry and exit delta

The current transient driver always creates a packet object at its root and consumes array child receipts internally; it has no safe root-array entry or accepted-item event. `🗑️generated/native-json/separate/sequence-cursor/sequence-api.rs` and `delta.md` stage the exact interface and ownership changes needed: bind the sealed parent array extent, capture an item only after the actual root-array acceptance, hold it through acknowledgment or cancellation, and require final root extent equality. The interface is intentionally unimplemented and cannot issue an item; it is not a working sequence cursor.

`sequence-law.json/.py` checked expected row/declaration item extents, escaped Unicode, nesting and invalid close syntax across 118 byte partitions against Python JSON and SQLite JSON. It does not execute the Rust interface or prove the driver implementation.


## Streaming row-to-cell consumer

`🗑️generated/native-json/separate/row-sequence/packet-rows.rs` stages a two-level original-sequence consumer. It holds each row and cell until explicit acknowledgment, enforces ordinal continuity and cell count, and authors one-shot paid `XlsxCellValue::Empty`, `Boolean` or exact `Number` using the issued finite-number proof. Text and object forms remain candidate spans requiring downstream decoding and formula/error validation. The caller must connect acknowledgment to actual accepted command authority; no worksheet mutation is performed here.

`driver-fixture.rs` compiles the actual staged transient sequence driver and row consumer with simplified provider, effect, paged-list and XLSX value mocks, while extracting the canonical character/number helper. `driver-law.py` passed 93 cases against Python/SQLite across mock page sizes 1, 7 and 64, including cancellation with a held cell, denied turns, numeric bit patterns, empty rows and invalid nested cells. In this corpus the largest mock source block was 64 bytes and the largest observed row advance was 140 Work units; these are observations under the mock, not production cost bounds. No Cargo or workspace build ran; real source custody, text/object handling and transaction integration remain unverified.


### Source-bound array declaration candidate

The isolated `🗑️generated/native-json/separate/array-declaration/` candidate reads the four exact number field receipts as canonical unsigned u32 values, tests ordered inclusive bounds, and retains the original verified nonblank formula span. Each proof is checked against the completed object and original source. Its fixture compiles the actual transient driver, object fields, and staged readers with a minimal provider/effect model. Forty-eight cases across four page sizes agreed with Python JSON and SQLite JSON type, covering u32 limits, noninteger spellings, rectangle ordering, Unicode whitespace and escaped formulas, and grant denial. This remains unmounted; containment and overlap are owned by the later occupancy stage.


### Transient row fact and layout candidate

The isolated `🗑️generated/native-json/separate/row-layout/` stage authenticates the cursor and independently retained cells span against the same source turn before comparing their exact extents. It emits only a held row boundary or terminal totals. The copied transient scanner fixture executed 93 row cases with these fact assertions and Python/SQLite expectations, including sparse empty rows and cancellation. The candidate layout preserves nonempty row ordinals and stages funded retirement; it has not been compiled because the fixture page-list model lacks the real quote and reborrow interfaces. Its former raw sealed identity was removed, so occupancy requires a matching proof-based binding before integration.


### Sparse row layout and array occupancy composition

The isolated `🗑️generated/native-json/separate/row-layout/` fixture now compiles the sparse layout and executes it against the real transient row driver, using a fixture-only page-list and grant model. Ninety-three Python/SQLite row cases cover sparse ordinals and funded retirement. A further 300 scanner-to-occupancy cases agree with independent Python rectangle sets and SQLite JSON type across three page sizes. The test assembler owns its arrays sequence from the packet header and processes each held object before acknowledgment. The production occupancy candidate uses retained source proof in place of pointer identity, but the private assembler and retention of the exact declaration object proof remain unfinished; same-source membership alone is insufficient authority. No Cargo build or live mount was performed.


### Exact array-item custody

The isolated `row-layout/array-item-stream.rs` derives its private sequence solely from the live packet header, retains the parked object receipt and validates its source, extent and ordinal before use. The staged object fields and verified declaration preserve that exact object extent; coverage admission requires a matching currently held stream object. The 300-case integrated corpus passed again, now including cancellation and denied retirement while an object is held. The reusable outer assembler still needs to own the full field, reader, declaration and coverage lifecycle; fixture `cover()` remains a test-only orchestrator.


### Stable paged occupancy candidate

The isolated `row-layout/stable-paged-bitmap.rs` reserves and initializes its boxed list through the existing `CloneBacking`, retaining a stable list address across moves of its outer owner. Reservation and release use the fine-grained list header, selection and selected-frontier APIs, with one bitmap word appended or retired per turn. Its address-checking list model and actual clone-backing source passed 13 cancellation cuts at eight Work units while alternating the owner between distinct slots, including all 256 words and mutation. The integrated staged assembler and occupancy passed 301 Python rectangle-set and SQLite JSON cases with actual clone backing and a modeled list. A native list run is still required: the fixture models page selection and reservation, and value facade reexports for the three selector types and clone backing are needed before mounting.


### Native bitmap fixture staged

The staged `row-layout/bitmap-native.rs` uses the real value facade, `EffectBank`/`Wallet` and allocation observer, and contains a compile guard for the four required facade exports. Its neutral `bitmap-law.json` covers 256 words, three mutations and twelve cancellation cuts; `bitmap-oracle.py` independently checked the expected shape and values using SQLite JSON and Python. The fixture exercises eight-Work-unit construction and retirement, paid reads and mutations, denied grants, and relocation of the outer owner on every turn. It has not been compiled or run against native PagedList: the exact facade reexports and production test target are not yet applied.


### Native fixture patch and lock impact

The isolated `row-layout/native-bitmap.patch` stages the minimal value facade exports and clone-engine dependency, the XLSX test-only dependencies and native target, and paired short bitmap, fixture and neutral-law files. Its manifest records five SHA-256 preimages and three required-absent targets; the verification script confirmed them. Both root and XLSX lockfiles already contain the needed local packages, so the patch only adds existing-package dependency edges: the value facade gains the clone engine in both locks and the XLSX package gains the admission and allocator test packages in its own lock. TOML and JSON parsing, test-target and package path checks, Rust syntax, and the 256-byte path ceiling passed. No source was applied and the native test has not run.


### Packet consumer handoff

The isolated `row-layout/packet-consumer.rs` retains the packet Cells source, drives the current transient rows and sparse layout, and then drives the packet-derived stable paged array assembler. A held cell is exposed by reference and is acknowledged only through an explicit one-shot call; cancellation closes its cursor without acknowledging it. After every cell has been accepted, the coordinator transfers the sealed layout and optional coverage together to `PacketGeometry`, which has funded reverse retirement. The fixture ran 301 independent Python rectangle-set/SQLite cases, plus no arrays, empty arrays, blank formula rejection and a single-cell array. It checked held-cell replay, denied and duplicate acknowledgment, cancellation with a held cell, and no new octet/block reads during held replay or cancellation. The test uses the real staged JSON scanner and clone backing, with modeled PagedList and effects; it is not a native workspace build. The downstream caller is responsible for making the acceptance decision: no actual worksheet mutation receipt is bound yet. The coordinator does not establish an eight-Work ceiling for the entire packet path.


### Two-phase cell staging receipt

The isolated `row-layout/cell-staging.rs` takes exclusive ownership of the packet coordinator, retains each original cell proof with fixed row, column, kind and finite-number-bit hints, and appends it into funded pages. Only a private receipt borrowed from the actual occupied slot can acknowledge the matching held source cell; later placement and command authoring consume the retained packet, and this receipt makes no worksheet publication claim. Text remains in the original source. The isolated fixture passed 301 Python/SQLite geometry cases, 11 general cancellation cuts, and targeted cancellation before append and after append before acknowledgment without new source byte reads. A separate mixed-value oracle found a fixed 120-byte proof payload per cell in its model for both short and 4,096-byte text; the model reserves 120,000 bytes for a 1,000-slot page and does not measure native allocation. Real PagedList/effect integration, worksheet routing, command authorship and publication remain unverified.


## Sparse worksheet occupancy and ordinal authority

The staged `🗑️generated/native-json/separate/row-layout/worksheet-sparse-index.rs` traverses the selected worksheet once, retains only addressed first-physical cell hits, and permits vacancy only after traversal and sheet-data validation complete. Explicit worksheet addresses need not be sorted. It authenticates the retained original Cells span on every turn, and requires `XlsxWorksheetAuthority::matches_ordinal` for the placement ordinal. Index birth, probes, and retirement preserve their original authorities and paid progress.

The isolated fixture compiled and passed 180 independently checked SQLite first-physical and OpenPyXL placement cases, including out-of-order addresses, duplicates, ordinal mismatch, denied turns, cancellation, and invalid sheet data. Its worksheet cursor, authority, list, and effects are models; it is not a native integration test. The result is a cell position, not original cell values or existing worksheet array legality. The real PasteFrontier placement custody, mounted selector, native allocation contracts, and command authoring remain integration work.


## Target array guard

`🗑️generated/native-json/separate/row-layout/target-array-guard.rs` stages a held-group consumer for the production `SheetGroupWork` entry. It retains a fresh scalar router, checks the group ordinal, path, bounds, selected worksheet and original packet on each turn, and classifies untouched, fully covered, or partial groups after excluding incoming array cells. The adjacent `sheet-groups-target.patch` proposes the exact selected worksheet identity hook; it depends on the staged ordinal selector and worksheet-read visibility. This classification alone is not command acceptance. Incoming array collision/update/create checks and full replacement command custody are still required.

The actual Rust counting primitive passed 600 independent SQLite cases. An isolated compiled guard and scalar router passed 180 packet cases, including no-grant and cancellation turns; the fixture models the held group, worksheet source and retained allocation effects. Production integration and native compilation have not been verified.


## Original worksheet array source

`🗑️generated/native-json/separate/row-layout/original-sheet-groups.rs` stages the production two-pass worksheet array cursor against an exact original worksheet read and ordinal authority, without the insertion-only revision owner. It accepts fresh authenticated read and authority on every turn, and retains lease, snapshot, physical part and ordinal for source checks and cancellation retirement. The guard accepts a fresh group reference each turn, avoiding an extra self-reference. Its staged reserved-job adapter creates the original JSON turn inside the paid effect and turns partial scalar coverage into the existing partial-array fault.

The owner and reserved-job adapter have not been tested with production types; the type fixture uses modeled StepContext and group source, and does not execute the reserved-job adapter. No command entry or publication gate is mounted. A stable issued placement, exact raw packet authority, and native source/retirement integration remain necessary.


## Original paste placement and raw packet handoff

The typed clipboard schema contains `packBytes: Option<Vec<u8>>`; counted input represents those bytes as a numeric Value array. The staged `packet-envelope/transient` provider retains the actual `FragmentTake` object, uses `ClipboardFieldReader` to select its `packBytes` field, and reads those octets under its issued source. The host must provide a genuine owned-value retirement factory; the staged packet owner and handback are not a mounted host path.

The adjacent `row-layout/paste-input-native.patch` and `paste-frontier-native.patch` stage a paid raw handoff before typed decoding, with action placement and worksheet read captured first. Unsupported non-object shapes have a funded fallback to the typed decoder. A short-lived placement view is authorized against the actual request and worksheet, then bound inside the source effect to the exact original object. `raw-packet-native.patch` and `counted-packet-native.patch` stage a selected-field consumer turn; `scalar-routing-native.rs` checks its source identity and rechecks placement geometry on every turn.

The extracted placement binding passed 16 SQLite-compared cases; a compiled router variant passed 180 OpenPyXL/SQLite cases with modeled placement and lease providers. Full source-turn issuer binding, handback integration, changed error ordering, actual host factory, production compilation, and publication gating remain unresolved. These patches are staging only.


## Counted source admission stage

`🗑️generated/native-json/separate/row-layout/native-fragment-factory.rs` funds creation of the framework `OwnedValueRetirementFactory<DslValue>` using its exact Arc birth quote. A small isolated executable of the real staged admission function observed the expected Arc allocation and no allocation for seven grant shortfalls; the effect and factory traits were modeled, and SQLite checked the grant outcomes.

`native-source-admission.rs` stages the actual source-admission order from the raw PasteFrontier fragment through the paid framework Source birth, native seeded resident backing, Source publication, FragmentHandback and CountedPacket. Its Ready state means source custody only. This candidate has not been compiled against production APIs and does not implement cancellation, fallback handback, array guard orchestration or publication; it must not be mounted until those are added and verified.


## Source cancellation and issuer checks

The staged admission now seeds the resident before raw handoff, so prepublication cancellation can unwind the native backing and resident, cancel the real Source birth or staged admission, transfer the exact fragment authority back, and return the original raw fragment before factory retirement. A published resident is transferred to the existing FragmentHandback and CountedPacket owners; the subsequent reply/recover handback remains a required integration boundary and is not implemented. Factory retirement paths requiring original control also remain open. No fallback or publication may proceed while these owners remain.

A fixture extracted the actual framework `RetainedCloneSourceAdmissionBirth` state machine and exercised six cancellation cuts, including partial allocation, each seed block, and placed input. It checked the quoted copy and work on each paid step, denied turns, exact input return, and capacity/release equality; SQLite provided independent checks. The authority type, work binding and effect are modeled, so this is not a native host cancellation test. The staged `counted-packet-issuer.patch` checks the existing FragmentHandback source issuer before paying or moving custody; its extracted method passed four modeled SQLite-compared cases including wrong issuer with donor preserved.


## Compact staged cell custody

The isolated `🗑️generated/compact-spans/app` candidate stores one 16-byte source span record per cell in `OriginalSpanBatch`, retaining the original Cells array authority once. It rederives cell shape and finite number bits from the source-issued span. It pays for an occupied-slot lookup and checks the exact held span before acknowledging the consumer. Geometry comes from the existing paid `PacketRowPosition`, including array-excluded cells, rather than retained per-cell row and column fields. `span-batch-query.patch` adds read-only `len` and `allocated_bytes` methods; the original batch and its separate law are untouched.

The stage gates batch reservations and appends on actual grants and work; lookup and acknowledgment reserve copy budget for both the transient span and receipt, and denied turns leave the slot held. Cancellation after slot occupation and before acknowledgment returned custody without another source byte read. A constrained modeled-effect case completed that acknowledgment with Work 8. `repo tools exec --light python -- <ticket>/🗑️generated/compact-spans/app/run.py` compiled the actual staged scanner/consumer and ran 270 mixed-type packet cases against SQLite, OpenPyXL and Python JSON, including exact binary64 bits and array exclusions. PagedList, effects and placement authority in the fixture are modeled; native allocation bounds and production Cargo compilation are not proved. The compact batch types need an explicit Pack facade export before use by XLSX.
