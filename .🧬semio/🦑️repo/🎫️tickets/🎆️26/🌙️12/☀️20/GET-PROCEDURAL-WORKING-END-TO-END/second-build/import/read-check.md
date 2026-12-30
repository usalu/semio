# Read-check of import27 (series 01-07)

No cargo ran. Rust is still uncompiled; everything about it below comes from reading definitions.

## Faults fixed
| # | kind | fault | file | fix | patch |
|--|--|--|--|--|--|
|1|compile|exhaustive `match` on `Widget` without `InputContent`|generation2d editor inspection panel|arm added|03|
|2|compile (test)|same|flow host authoring law `🔍️serde`|arm added|03|
|3|blobs|a holder released and wanted again before the release was sent (delete, undo) was registered and then released|content-feed `🚚️feed` (Rust, TS)|`want` drops the queued release; `undo` scenario extended (fails without)|03, 05|
|4|blobs|retry after a cancel that no step had drained released the re-registered holders|same|`retry` drops queued releases of held holders; `cancel` scenario extended (fails without)|03, 05|
|5|blobs|holder `{window}/{root}` is shared by two app instances: one releases the other's file, which is never fed again|extension runtime, extension routing (Rust, TS)|`content.write`/`content.release` are session capabilities; the extension keeps `{session}/{holder}`|01, 03|
|6|blobs|closing an instance released nothing; the files stayed until the worker ended (budget 512 MiB)|extension routing TS, ShellHost|`holds()` + `content.release {"holder":""}` on close; test added|01, 03|
|7|speed|a call stopped at the leaf end: 61440 + 4096 per leaf, so about 1530 round trips for 50 MB, not 870|content-feed, both shells, schema, fixtures|a call may end in the next leaf (`$next`); 4 writes instead of 7 for 200000 bytes|03, 05|
|8|UI|progress after Cancel could set the status back to "loading" with no end|`use-stored-meshes`|aborted loads publish nothing|06|
|9|UI|slices of 50000 facets or lines; text STL computed all normals in one unsliced pass; index fill unsliced|stored mesh decoder|5000 per slice, normals per facet, indices sliced. Worst slice measured (bun): 4.2 ms binary 1M facets, 2.8 ms text 150k|06|
|10|UI|border lines built synchronously up to 100000 triangles|mesh geometry|limit 10000 triangles|06|
|11|channel 28|`commit-witness-capability.json` still admitted 27 (bun test failed)|execution-lease fixture|28; older case 27|07|
|12|channel 28|catalog publication fixture held current 27, future 27 (test asserts `APP_CHANNEL_VERSION`; not run)|registry fixture|28, future 29|07|

## The author's two risks (by reading, no compile)
- `#[dsl(block)] Option<BlobReference>`: holds. `DslRecord` implements `DslField` and `BorrowedDslField`, and `Option<record>` with `block` is used elsewhere.
- Mounted decoder: consistent. `file` is widget field 1, `BlobReference` fields are positional 0/1/2, `u64` encodes as `TAG_UINT` = role `Unsigned`. Still no test.

## Round trip cost
Per call: the shell reads up to two 64 KiB leaves and builds one frame; one extension turn (copy into the page, hash); one requester command turn (receipt, next call, publication every 5 %). The React shell serializes every extension request of one requester (`serializePerActor`), so several outstanding pages would not overlap: not implemented. Larger pages do not fit the 64 KiB request. 50 MB is now about 854-870 calls (unmeasured in a browser).

## Checked, no fault found
STL reader ranges (short last page, header across pages, "solid" binary, count against size, truncation, non-finite values), store pages and hashing, channel constant 28 in Rust and TS, crate dependencies of new uses, extended matches apart from 1 and 2, `ImportDocument` literals.

## Open
- Compile, TypeScript typecheck, `Cargo.lock`.
- A lost extension worker: the gate stays `Ready` and never feeds again.
- A closed window (not instance) keeps its holds until the instance closes.
- wgpu native ends a session with claims only, so its extensions keep content; wgpu browser, MCP and headless still do not splice `content.write`.
- Geometry copies and GPU upload of a 1.5M-triangle mesh are not sliced; not seen in a browser.
- Fixtures still on channel 26 predate this series (see hand-over).
- release27 has moved on in files outside the series (import27 does not have them); the series applies to it with `-F0`, 297 files equal to import27.

## Verification
bun 1.4.2: 46/46 in 8 files (content-feed 12, STL importer, stored mesh, SQLite widget, lease capability, extension claims, content delivery, extension lane); 54 changed TS files transpile. Third-party packages were linked into `import27/node_modules` for the run and unlinked afterwards.

# Read-check of 08, 09, 10

Same method, no cargo.

## Faults fixed
| # | kind | fault | file | fix | patch |
|--|--|--|--|--|--|
|13|compile (test)|`THREE_MF_FILE_LIMIT` not in scope|brep mesh `content-mesh` tests|import|08|
|14|zip bomb|the 32 MB model limit counted only entries ending `.model`; a package naming other parts could inflate and keep 64 MB per part|stdio 3MF reader, `content-3mf`|`decode_3mf_within`: one budget over every part read|08|
|15|zip bomb|the React 3MF decoder had a per-part limit only|stored mesh `3mf`|one budget|08|
|16|broken package|XML elements nested without limit overflow the stack (3MF, SVG, every XML reader)|stdio XML `parse_node`|at most 512 levels|08|
|17|broken package|3MF transforms could overflow to non-finite coordinates|`content-3mf`|refused|08|
|18|UI|unterminated XML comments made the tag scan quadratic; OBJ continuation lines unbounded; 3MF progress ran backwards|`3mf`, `obj` decoders|bounded|08|
|19|size|brep mesh pulled the stdio mesh import's default `dwg` feature|brep mesh `Cargo.toml`|`default-features = false` (the block hubs crate already builds it so)|08|
|20|lost worker|each call a lost worker took down counted as one loss: a few parallel replies reached "cannot be read here"|content-feed gate (Rust, TS), `feeds.json`|counted once until a new call went out|10|
|21|lost worker|the evaluation was owed again with its old progress, so it was sent as `resume` without input to the new worker, which refuses it|preview `recover_lost_content` and its 2D/3D callers|the progress of that node is dropped|10|

## Asked, and found by reading
- Moved scene writer and shared preview feed: dependencies, features and visibility resolve; no cycle (the pdf reader does not depend on the drawing import). `neural_engine::Noticed` is the diagnostic type. Guest crates gain no new `wasm32-wasip2` gate.
- `import3mf`: registration, job dispatch, terminology (en, de), catalogue, translations and channel fixtures list it. The component descriptor is regenerated by the build. No further exhaustive match on `Widget` or on the changed enums.
- Removed inline payload: no caller, command literal or fixture still passes `payload` to `importDrawing`; agents can now import a drawing only as a stored file.
- Native file converter (generation2d composers): the React shell only builds the conversion graph from the plugins' declared entries (conflict report) and never runs a composer or answers `io-run`. Composers run in the native hosts (wasmtime node host, headless). The browser product does not use it.
- One-turn 3MF and STEP decode: not cheaply cuttable. Both time goes into one recursive parse (`XmlSnapshot::import_utf8`, the STEP text parse) that the step machinery cannot suspend; splitting per part or per build item would not shorten the long turn, because one model part holds nearly all of it. The fix is a resumable reader (3MF model XML is flat and could be scanned like the OBJ reader). Turn time unmeasured.

## Open
- All of 08-10 uncompiled.
- With every preview window closed the files stay in the extension until a preview opens or the instance closes: `pending_effects` has no way to send an extension call, and 2D has no release command. A window-free release command in the four surfaces would close it.
- One-turn 3MF, STEP, SVG/DXF/DWG/PDF decode.
- `ZipArchive::parse` (framework deflate) adds offsets without overflow checks on 32-bit; a crafted end record can trap the worker (then three retries, then "cannot be read here").
- STEP and drawing paths: memory at the file limit unmeasured.

## Verification
Series 01-10 applies on release27 with `-F0`; 358 files equal import27. bun 1.4.2: 110/110 in 13 files, 62 TS files transpile. Third-party packages linked into `import27/node_modules` for the run and unlinked.
