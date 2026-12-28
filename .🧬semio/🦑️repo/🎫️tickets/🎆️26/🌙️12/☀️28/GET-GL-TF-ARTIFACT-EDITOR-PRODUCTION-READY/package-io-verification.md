# Package buffer ownership and GLB framing

The package importer takes the selected files by value. It moves direct sidecars into the package map and then into the snapshot. When two glTF buffer entries resolve to the same normalized URI, earlier entries receive copies and the last receives the original allocation. Images resolve before that allocation leaves the package map. Unresolved URIs and refusal ordering remain as before.

The GLB decoder now rejects a trailing partial chunk header even if the top-level length includes it. It borrows the declared part of the BIN chunk until constructing the snapshot, which removes an intermediate copy of that chunk. Its chunk scanner advances one fixed-size header at a time against the same immutable input and returns owned JSON/BIN ranges. The synchronous decoder drives that scanner today, and the retained import can pause it between headers.

Pick ingestion checks the still-available total byte budget against the exact padded base64 or UTF-8 length before allocating a decoded file. It rechecks admission after decoding and moves abandoned or replaced files out of the global picker lock before freeing them.

ZIP import checks the central directory record count before allocating the directory and checks the aggregate declared output size of the archive before expanding members. Stored entries whose compressed and raw lengths differ fail before copying the bytes. The 4,096-record ceiling includes directories in each ZIP. The prior 4,096-file and 1 GiB package-wide expansion limits still apply.

The Rust tests check single-reference and shared-reference allocation identity, preserved geometry bytes, rejection of all seven partial-header lengths, exact input budget boundaries, and ZIP directory and aggregate expansion boundaries. Native execution is pending the managed build reservation. The [independent oracle](package-io-oracle.ts) ran successfully. Khronos validated the external-buffer fixture and the complete GLB and rejected every partial header. glTF Transform resolved both primitives to the same expected position bytes. The base64-js and fflate decoders reproduced all pick budget results. fflate and Python's ZIP reader independently confirmed the ZIP limits fixture metadata.

The [source syntax check](rust-syntax-check.ts) parsed the changed glTF, shared ZIP and Base64 ingress Rust files. It does not replace native type checking or the runtime tests.

## GLB chunk layout and expanded resource ownership

The live GLB reader now refuses duplicate JSON or BIN chunks and a BIN chunk after an intervening extension. It continues to skip unknown chunk types and preserves the original ranges. The scanner returns a fixed typed error instead of allocating diagnostics while it scans. The package-facing decoder still formats errors. All five layout cases matched the [Khronos Validator oracle](glb-order-oracle.mjs) and the [Khronos chunk layout rules](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#chunks).

The package counts every resolved buffer, embedded data URI and newly encoded image against its output resource limit. Repeated references to one input file are charged independently before that file is copied or encoded. Image encoding now writes directly into one fallibly reserved string, and the controlled exporter writes each chunk directly into its already reserved destination. This removes the second full-size base64 string from ordinary image encoding and the scratch strings from controlled export. Independent Node Buffer verified all five package budgets and eight encoded data URI cases, including lengths on both sides of the controlled export chunk boundary. Both Rust changes passed syntax and scoped whitespace checks. Native execution remains pending.


## Original GLB headers and resource admission

The same fixed-header layout scanner now serves the live contiguous GLB reader and the test-mounted archive member reader. The archive fixture uses a twelve-byte scratch buffer and requests only the file header and chunk headers. Each offered page span and its consumption have separate funding boundaries. The test corpus includes stale header offsets, one-byte spans, grant denial, cancellation while a span is offered, and invalid declared length. The five layout cases and five fragmented widths passed the independent Khronos Validator fixture check. The standalone Rust proof is queued with a 192 MiB reservation. The shared package fixture still needs the native crate build, and the archive reader remains test-mounted.

The live package importer now parses the typed document before resolving its raw buffers. It accounts for existing embedded URI strings first, then admits each decoded buffer against the remaining budget. Oversized GLB BIN ranges fail before the copy. A Base64 or percent payload whose upper bound exceeds the remaining budget is checked for its exact decoded length before allocation. Legal payloads at the limit and the existing unresolved result for malformed payloads are preserved. The seven [inline-budget cases](inline-budget-oracle.mjs) passed base64-js and the URL codec independently. Native syntax parsing and the scoped whitespace check passed. Execution of the Rust integration suite is pending.

Standalone and packaged glTF JSON now share the same optional UTF-8 BOM handling. The package tests compare the resolved package buffers with the ordinary decoder on accepted cases. The independent fixture confirms the same leading BOM behavior through the Web TextDecoder. Browser archive input validation and Rust syntax checks passed after the change.

The 192 MiB standalone proof compiled the actual Rust GLB scanner and matched all five Khronos-checked cases in both contiguous and fragmented modes. The fragmented checks ran at widths 1, 3, 7, 9 and 16 bytes. The separate package integration fixture still awaits the crate build.

Package sidecar resolution now selects the URI path before percent decoding. Query and fragment components are excluded from the filename, while percent-encoded filename characters are retained. The seven [URI vectors](resource-paths-oracle.mjs) matched the Web URL parser. Khronos accepted the updated ZIP smoke input with a versioned sidecar URI. The native package crate and exact browser smoke still await the release.

The retained GLB reader now hands off its verified ranges with the original package member binding. The fixture checks denied and one-shot handoff, then opens paid JSON and BIN readers from the handed-off binding and compares their original page spans. This path remains test-mounted pending crate execution.

The isolated inline-budget proof reached rustc and found an invalid import left behind when the bounded decoder moved into its own module. The import was removed and the 192 MiB proof was resubmitted. The independent JS oracle remains green.

Synchronous GLB export now reuses the serialized JSON vector as the output container, with fallible reservation and in-place header layout. It also avoids a duplicate buffer-URI pass. Three canonical reference exports passed Khronos validation, covering no BIN, padded BIN, and aligned BIN. The Rust writer proof is queued to compare exact bytes and confirm that already-admitted capacity retains the original allocation.

The editor’s Save File As command now borrows the snapshot’s original binary buffers and clones only the document metadata it edits for export. Image data URIs are validated without allocating a decoded copy. The neutral fixture verifies both position and color accessors in self-contained GLB and glTF output through glTF Transform and Khronos, along with image URI validity through independent Web codecs. The Pages smoke archive now contains two ZIP sidecars and verifies each in both export formats. The input fixture passes; full browser execution awaits the release.
