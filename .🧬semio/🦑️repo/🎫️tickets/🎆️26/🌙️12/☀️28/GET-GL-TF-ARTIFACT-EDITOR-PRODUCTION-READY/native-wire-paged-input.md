# Native wire and paged input verification

## Wire values

The glTF JSON tree uses the native tree receiver and keeps object members in declaration order. The receiver maps numbers to the same finite floating-point representation as the synchronous glTF codec. The asset's extension and extras fields use a typed receive factory to distinguish missing fields from explicit JSON null.

Accessor component numbers, accessor shape spellings, alpha modes, animation targets, and interpolation modes use native scalar or enum receivers. The independent Ajv checks passed against the snapshot schema. The JSONC parser checks passed for null, ordered metadata, and the expected JSON wire representation. Native Rust syntax checking passed. The native receipt and cancellation suites await a compiler grant.

The synchronous camera importer now takes each owned wire field from the input record. A fixture verifies that camera and projection extras retain explicit null, and that ordered extensions survive canonical export. Khronos accepted the camera fixture and the JSON oracle verified order and presence. The perspective and orthographic payloads also have typed receivers using the same metadata-presence rule. The Rust fixture compares them with the synchronous wire codec. The camera's tagged outer record now stages native branch selection from a flattened record subset. The framework corpus includes malformed values in the inactive projection and checks that only the selected branch is received. The actual glTF fixture compares the typed parent with the synchronous wire codec. The new camera and receiver suites have passed syntax checks and still require native execution.

## Paged inputs

The package owner hands off original pages by stable member ordinal. The byte-list source now quotes the exact path to a leaf and lends only that leaf's occupied suffix up to the requested bound. The caller budgets each byte it scans or copies. A zero-byte or end-of-file request produces no work or borrow, and an insufficient path grant leaves the state untouched.

The Rust regression checks data, exact path work, stable original storage, refusal for an out-of-range index, and no work or borrow on an insufficient grant. Lodash independently reproduced all eight fixture slices. The modified sources passed Rust syntax parsing and a scoped whitespace check. Native execution is pending.

The current original JSON source takes a contiguous immutable byte slice. The generic grammar can access paged input, but its bulk path calls the per-byte lookup inside a chunk-sized work charge. Enabling that path for the original decoder would undercount repeated page-tree traversal. The paid span API provides a way to make that cost explicit. The multipart import and publication paths are still under integration.

## Full document receiving

The accessor, sparse accessor, buffer, animation, skin, material, image, texture and sampler owners now derive native receiving with their existing wire names and defaults. Their extras and extensions use the same explicit-null presence rule as the asset. A neutral corpus covers nine leaf records and passed independent Ajv validation.

Scene, primitive and morph targets use an ordered attribute receiver. It validates each member under a separate funded turn before moving the key and numeric value into its original typed vector. The root document now binds these receivers, including flattened camera projection selection.

A test-mounted editor wire receiver feeds the same stable JSON slice through the existing first-party Original JSON Source. It keeps both the parser and the typed document in original custody, and retires the parser before the unpublished document following cancellation. The document is visible only after the outer take outcome confirms the transfer. Nine document wire cases matched the independent JSONC and Ajv oracle. Rust syntax checks passed, and the funded runtime tests, resource binding and atomic publication remain pending.


The shared JSON string-token source already had separate span lookup and payload work budgets. Its paged-list adapter now quotes one leaf lookup and lends that leaf’s original suffix to the existing funded fast path. EOF and out-of-range positions provide no span. The seven [page-span vectors](json-page-spans-oracle.mjs) passed Lodash and the Web encoding codec, and the Rust test checks source allocation identity, exact traversal work, boundary positions and original bytes. Syntax and scoped whitespace checks passed. The larger original glTF grammar still needs a source-aware paged receiving route, along with native execution of the string-token and page fixture.
