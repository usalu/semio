# Block 5D to Puzzle 5D media audit

The current `catalog:out` → `kit:in` wire is not compatible. Both ports advertise `Kit × Type` with `kit.catalog`, but Block 5D writes root fields `parts`, `grips`, `fasteners`, `ropes`, and `kindCompatibility`; the retained Puzzle 5D importer accepts only `schema`, `objectKinds`, `vortexKinds`, `cableKinds`, `attractionKinds`, and `kindCompatibility`, and rejects unknown root keys. It accepts the 3D-style manifest only, rejects nonempty cable/attraction kinds instead of dropping them, and applies accepted catalog data via its bounded, checkpointed original import job. This is a source audit, not a mounted media test.

The mismatch is broader than key names. Block’s current serializer (`🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧩️puzzle/🦀️.rs`) omits the authored grip ID, writes 2D and 3D grip geometry in separate nested records, keeps only the first representation’s mesh URL, and drops other representation metadata, part presentation/pose, identity metadata, attributes, authors and compatibility IDs. The Puzzle importer accepts one `meshUrl`, constructs representation ID `mesh`, converts each vortex to a catalog grip template with an invented `g<index>` ID, and retains only 3D point/direction/radius. Renaming fields would still corrupt identity and both-dimensional geometry.

Puzzle’s actual catalog owner is `🧬️schema/🧱️document-records/🦀️.rs`: `Puzzle5dKindCatalogs` contains `parts`, `grips`, `fasteners`, and `ropes`; `Puzzle5dCatalogPartKind` owns representations, grip templates, attributes and authors; a representation has stable ID, name, URL, MIME, tags, LOD and description. `Puzzle5dGripTemplate` has an ID, kind, 3D point/direction and radius but no 2D angle or radius and no part-level 2D presentation/3D default pose. Its placed `Puzzle5dGrip` separately carries `2d` and `3d` records, and the board reads the placed 2D angle/radius. `Puzzle5dKindCompatibility` has source/target and flags, but no Block compatibility ID. Therefore an exact unplaced kind transfer cannot be solved solely in the port parser: the persisted native kind schema and kind-to-instance materialization must represent the missing 2D and 3D defaults and stable compatibility identity. Do not silently invent a placed part or infer planar placement from unrelated 3D coordinates.

An existing bilateral owner, `Puzzle 5D/🚪️io/📇️routes/🔀️hubs/🦀️.rs`, provides `from_block` and `block`. `from_block` preserves part/representation/grip IDs and 3D fields into an unplaced catalog but expressly emits `puzzle5d.block5d.detail-dropped` for part presentation, board grip placement, variant, attributes and authors. Its reverse path prefers a placed instance for 2D/3D data, falls back to catalog grip templates with 2D zeros, filters unused grip kinds, and generates compatibility IDs. It is an important shared conversion owner and evidence of the missing native fields, not an exact solution. The retained port tests in `✏️editor/🧪️tests/🔬️unit/🔌️in-port-and-lane-verbs/🦀️.rs` cover actual mounted delivery, idempotent upsert, 3D-shaped media and archive ownership, but do not feed a real Block 5D export. The language-neutral `🗂️catalog-roundtrip.json` covers native 5D catalog persistence, not this cross-app seam.

Recommended bilateral correction:

1. Define one shared, language-agnostic 5D catalog fragment and matching media kind in a neutral catalog/schema owner; update Block 5D output and Puzzle 5D input/acceptance together. The existing Block `kit.catalog` artifact declaration itself labels the kind `3d`; do not present a dimension-ambiguous 5D payload under that identity. Preserve the genuine 3D port contract independently and make any intentionally lossy dimensional projection explicit with diagnostics.

2. Schema-first extend the Puzzle 5D kind catalog and all corresponding serializations/mutations to carry the authored part identity, 2D presentation and 3D defaults; each grip’s original ID, kind, 2D angle/radius and 3D point/direction/radius; all representation IDs and available metadata; unreferenced grip kinds; and compatibility rule identity. Make MIME/frame/unit or attribute gaps explicit where the two existing models differ, rather than fabricate values. Update kind placement to seed both instance projections from the same retained template and update the existing Block↔Puzzle hub conversions to use the same semantics.

3. Wire the retained import job to validate its dimensional schema and capacities, upsert by authored stable IDs, preserve every selected row, and publish one atomic event-sourced catalog update. Cover duplicate deliveries, conflicting IDs, invalid/oversized payloads, cancellation and no-partial-mutation. Include multi-representation and two grips sharing a kind with distinct IDs/2D and 3D coordinates, unreferenced kinds, directional compatibility and non-default pose. Validate with an independent JSON/schema implementation, then mount the actual Block exporter and Puzzle importer and test archive save/reopen and kind placement in both views. Keep the existing 3D media law separate.

No source was changed, no compiler or build graph was started, and no new passing cross-app test is claimed.


## Producer correction

The initial audit predates the existing exact geometry exchange path: Block already implements the bounded `block5d.catalog.geometry.v2` profile and ZIP bundle, and Puzzle has a retained importer for those profiles. Block 5D `catalog:out` now shares that exact producer with `geometry:out` instead of emitting the lossy legacy manifest. Both outputs advertise the distinct `kit.catalog.5d` kind, and Block 5D registers a descriptor with 5D dimensionality and the exact geometry schema. The separate Block 3D catalog declaration and producer are unchanged. Puzzle's corresponding `catalog5d:in` is being implemented independently.

The new neutral `catalog-media.json` records both output ports, their media kind, and the exact schema; a test calls both actual Block media exports and compares their parsed geometry. Independent Ajv validation of the contract fixture passed in managed run `20270101T113335182Z-79730-3jk73i`. Rust and mounted cross-app delivery were not run in this step because native and release builds are active; no end-to-end pass is claimed. Existing geometry bounds and URL/bundle admission still apply.

A lightweight source consistency check confirmed the fixture, exact schema owner and shared output branch agree (`20270101T113434937Z-80704-7x5766`); it does not execute Rust or mounted media.
The independent source check for the unchanged 3D `kit.catalog` declaration and dimensional descriptor passed (`20270101T113504207Z-81198-a8cjyy`); it is not a 3D runtime test.

## Current source checkpoint

Block 5D now declares the exact catalog as kit.catalog.5d and uses the existing
bounded geometry serializer for both named catalog outputs. Puzzle 5D declares a
matching catalog5d:in input and routes it to the retained geometry decoder.
The 3D kind continues to use its existing route. See the Puzzle consumer note
for its admission checks and pending mounted verification.

Puzzle's registered reverse BlockHub now reads a nonempty authored catalog grip
template before consulting any placed instance. This fixes a round trip where a
user adds or edits a grip on a Puzzle instance after import and the instance
would otherwise replace the Block kind's full template. Kinds without grip
templates retain the existing placed-grip projection. The registry test uses
the original Block geometry fixture and a distinct edited Puzzle grip, then
expects the original ordered grip rows and grip kinds in the exported Block.
The shared neutral case is verified by the independent jsonschema geometry
suite. All six cases passed in 20270101T113629946Z-82951-mo2vby. This also
corrected a stale checksum for the unchanged HEAD input by checking its exact
bytes and keeping the prior authored camera and rope assertions. Rust syntax
passed in 20270101T113558286Z-82167-ynxe4v. The native registry assertions and the
mounted two-app media handoff have not run. Pages still serves its installed
proof while host admission holds the fresh release at its catalog step.



## Separately negotiated bundle

Workflow descriptors negotiate one intrinsic schema. The intrinsic codec supports `DslValue::Bytes`; Block 5D therefore declares `catalog-bundle:out` as `kit.catalog.5d.bundle`, with the exact existing `block5d.catalog.geometry.bundle.v1` schema and a matching kind descriptor. `catalog:out` and `geometry:out` remain fixed to the geometry-v2 JSON schema and now return the named `encoded-budget-exceeded` failure instead of silently publishing a ZIP on a differently negotiated schema. Puzzle separately advertises the matching bundle input. The existing bundle serializer admits bounded inline GLB data, and explicitly refuses retained byte URLs without a supplied authorized reader; this port does not implement source hydration or prove a mounted workflow. The synchronous serializer remains subject to its existing size caps.

The producer fixture now specifies the distinct bundle identity and its Rust law checks JSON overflow refusal plus the exact decoded original GLB bytes on the bundle output. Independent Ajv and source contract check passed (`20270101T114108753Z-88244-s7ql3p`). The Rust test, negotiation and mounted workflow remain unrun during the active native/release build.

The host negotiates one schema per media kind. The two 5D kind descriptors now
carry distinct English and German labels and fixed wire schemas. Producer
catalog and geometry ports emit the geometry-v2 text. The bundle port emits
intrinsic ZIP bytes with its own matching Puzzle input. The Lodash parity check
20270101T114335200Z-90986-kr5uv9 confirmed both producer kinds resolve to
distinct typed inputs in the shared fixture laws and that the structured
receiver keeps its legacy 3D source behavior. The final producer syntax check
passed in 20270101T114324263Z-90655-7kycqo.



## Retained bundle media bridge audit

The production `AppCommand::MediaOut` route enters `MembersCtx::produce_media` in `🧵️instance/🪢️members/📥️staging/🎞️media-transfer/🦀️.rs`, calls `export_media`, and encodes `MediaPayload::Intrinsic` with `MediaArtifact::encode_intrinsic`. Block 5D currently registers no `export-media:catalog-bundle:out` retained job, so the declared port falls back to `Block5dPlayApp::export_media` and synchronous `puzzle5d_geometry_bundle`. That invokes `puzzle5d_geometry_bundle_with` with a reader that returns `unavailable-catalog-byte-file`; it cannot hydrate `semio-blob:` sources. The separate direct-download command `exportPuzzleCatalog::retained_effect` emits a revision-bound `retained-zip-v1` plan to Shell and is not the typed media output.

`ArtifactMediaExportJobRequest` in `📜️declaration/🧩️app/🛬️lifted/🎬️media-export/🦀️.rs` owns the exact operation, canonical revision, `SnapshotRead`, child view and paid `ArtifactOutputChunks`; its creation in `🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs` is the natural production seam for a registered `export-media:catalog-bundle:out` job. It currently does not contain `DocumentOriginalReadAuthority`. Typed command staging installs that authority only for a qualified `DOCUMENT_ORIGINAL_READ_TOOLS` registration into `ArtifactOwnedToolJobContext`; the media job has a distinct preparation path and cannot borrow that context by assertion. A media-specific capability/wake capture must bind the actual media operation, instance, current document and canonical revision, with paid ownership and cancellation retirement. Then `DocumentCurrentByteReadSession` (`📜️declaration/👷️job/📖️original-read/📏️current-range.rs`) can borrow that authority, issue one canonical bounded page at a time, and close its request/reply under the same Source. The Puzzle retained export and STL source jobs demonstrate the corresponding command-side API, not an already authorized media-side grant. The native WGPU fallback still returns `os.current-byte-range-unavailable`; its source-owned successful path is not production activated.

The output half has a separate blocking ownership seam. `ArtifactMediaExportResult::into_batch_media` in `📜️declaration/🎞️media/🦀️.rs` synchronously allocates and flattens every output chunk, UTF-8 decodes it, and returns `MediaPayload::Structured`; `MembersCtx::export_media` calls that conversion after a retained poll. It has no `StepContext`, persistent assembly state, or original receiving Source. A new bytes variant or direct concatenation there would not establish paid allocation, bounded progress, cancellation, or correct physical page retirement. A production-safe continuation needs either a Source-bound resumable media-result accumulator that quotes and admits its destination, moves/retire pages incrementally and publishes `Intrinsic { schema, DslValue::Bytes }` under an exact receipt, or end-to-end segmented intrinsic media with equivalent custody. Preserve existing structured-text behavior and validate fixed schema/media type against the negotiated port. No framework change was made because the currently exposed completion path cannot transfer a multi-page ZIP without that missing ownership seam.


## Typed adaptation of the current file plan

`puzzle5d_geometry_plan` calls `catalog_plan::collect` over representation URLs in authored order. Its bounded list distinguishes canonical stored byte-file references from validated inline GLB base64, associates each row with its representation ordinal, verifies aggregate archive extent, substitutes `semio-catalog:meshes/<ordinal>.glb` into the exact geometry manifest, and serializes the plan with the canonical revision. `exportPuzzleCatalog::retained_effect` then emits this plan as a `retained-zip-v1` download effect after a 255 KiB plan bound. Browser Shell's `deliverRetainedZipPlan` validates paths, duplicate names, exact ZIP extent and revision; binds a current-document read; streams each stored member in bounded byte-file ranges into the segmented sink; checks GLB framing, owner liveness and current revision before closing. This is the named download route, not a typed media job.

The typed adaptation can reuse ordinal and canonical URL validation, but cannot reuse this serialized Value or Shell's download effect as an already paid media Source. `collect` currently synchronously decodes and re-encodes each inline GLB to validate canonical base64, while `finish` allocates plan JSON; a retained media job needs a resumable metadata projection, paid per-file source sessions and incremental archive writing into its own output, as well as the authority and intrinsic completion seams described above. A proposed deduplication of repeated byte-file URLs is not compatible with current Puzzle 5D import: `🖌️session/📥️snapshot-import/🧬️geometry/🦀️.rs` rejects a catalog member whose slot differs from its representation index and consumes each slot once. Reusing an earlier member would therefore fail import, while caching full duplicate bytes would add unaccounted memory. No code change was made because neither change is a bounded, ownership-preserving improvement within this scope.


## Named retained ZIP plan preflight

The actual Block 5D `exportPuzzleCatalog::retained_effect` previously decoded and validated every inline GLB while building a mixed stored-and-inline plan, only to reject a plan above the 255 KiB transport limit afterwards. It now scans at most 33 authored URL-bearing rows without allocation and, only when a canonical stored byte-file reference is present, sums inline base64 source byte lengths against that same limit before calling the existing planner. Since every such byte must appear in the serialized plan, an over-limit sum cannot fit regardless of JSON framing. It returns the existing `retained-catalog-plan-too-large` failure; the full existing validation and exact size check still apply to all other cases, and pure-inline fallback is unchanged. This improves the mounted named download producer; it does not hydrate typed media or alter byte-file custody.

`plan-limit.json` exercises exact and over-boundary lengths, cumulative lengths and pure-inline behavior. Independent Ajv and UTF-8 JSON lower-bound checks passed in `20270101T120355644Z-14346-flmb9v`. Rust helper and direct `retained_effect` tests are authored but not compiled or run; no parallel native build was started.


## Browser ZIP source-runtime check

Ticket input `🧪️block5d-catalog-zip-oracle.ts` executes the actual `deliverRetainedZipPlan` with the shared Block5D geometry fixture, an independently constructed multi-page GLB and a mock revision-bound byte reader. Independent Three.js fflate decoding verified the archive contains the unchanged exact geometry manifest and identical GLB bytes; a stale-revision variant confirmed the sink aborts and does not close. The bounded Bun run passed (`20270101T121646015Z-28049-vx51p3`). This exercises real browser-writer source logic with a synthetic plan and mock source: it is not a Rust-produced plan, real document authority, mounted Chrome acceptance, or a compiled release result. No production source changed in this check.


## Browser ZIP-to-staged-byte adapter check

The ticket input `🧪️block5d-catalog-zip-oracle.ts` now drives the actual browser retained ZIP writer into `pickPortableCatalogV1`, the real `createByteFileStagingV1`, and the verified byte-tree `readByteFile` using an IndexedDB test double. The neutral Block5D geometry fixture and a multi-page GLB survived archive creation, independent Three.js fflate decode, catalog slot binding, claimed-byte staging, canonical stored-reference parsing and byte-tree readback. The test transferred and retired the staged holder, refused a damaged member without leaving holders, and confirmed a stale export source aborts before output close. Bun run `20270101T122422604Z-36552-7wqecp` passed. A prior local script attempt (`20270101T122412618Z-36357-z6rj43`) failed due to a test variable shadow; the script was corrected before the passing run. Export source authority is mocked, and this does not execute the Rust catalog mutation, a mounted browser or a compiled release.


## Installed Chrome ZIP and IndexedDB staging

The ticket inputs `🧪️block5d-catalog-chrome.ts` and `🧪️verify-block5d-catalog-chrome.ts` execute the actual retained ZIP writer, portable-catalog picker, verified byte-file staging and byte-tree reader in installed Chrome using real IndexedDB. A 98,496-byte GLB built from the neutral Block5D geometry fixture crosses multiple bounded ranges; independent fflate ZIP decoding and Noble BLAKE3 validate archive bytes and the source claim. The run verifies exact manifest and mesh readback, staged holder transfer and retirement, corrupted-member refusal, stale-source abort before sink close, and zero page errors. The source authority and generated plan are explicitly mocked, and this does not execute Rust import mutation or mounted Pages.

Bun browser bundle required `--define=import.meta.vitest=undefined` to exclude repository test-only imports; the first attempt without it failed on the browser-incompatible `node:url` test import (`20270101T123524902Z-77990-f8w796`). The corrected bundle succeeded and installed-Chrome/IndexedDB run `20270101T123534991Z-78679-m6pfmk` passed with four range reads across success and stale variants, one staged source, zero remaining holders and zero page errors.


## Puzzle5D staged catalog save boundary

The installed local Pages receipt documented earlier predates these current source changes, and no receipt-pinned current Puzzle5D mounted artifact was established. No stale WASM was copied or treated as current evidence.

The registered Puzzle5D app fixture now has `staged_catalog_placement_and_root_survive_app_save_and_reopen`: it dispatches the staged portable-catalog import through the actual action, places the authored kind, saves and reopens both text and pack documents, compares the full projection, checks the authored representation URL and placed-part resolver, and enumerates the expected stored byte root after reopening. Its neutral `catalog-byte-save.json` fixture passed independent Ajv and root-byte checks (`20270101T124047398Z-99735-ccur88`). The test is authored but has not been compiled or run under the active native/release workload. Snapshot root enumeration verifies the app's publication declaration, not actual browser blob pinning or mounted save/reload; the earlier real-Chrome staging check covers staging cleanup only. A `repo test-file` dry-run request waited behind current repository infrastructure and was canceled without starting a test.

## Paged plans for mixed stored and inline catalogs

Block3D and Block5D now use their normal retained download completion when a valid mixed catalog's plan exceeds the 255 KiB guest effect body. The identified segmented payload contains only the plan. The shell drains it as bounded UTF-8 before resolving any mesh range, validates the actor's snapshot, and delivers a normal application/zip. The same small plan stays in the compact guest effect. Both paths use the existing complete 3 MiB ZIP budget. The paged plan has its own 5 MiB cap to account for base64, embedded JSON escaping and attachment references. Cancellation during a stalled producer page releases the shell wait and does not open the ZIP destination. Late page replies cannot publish a file.

The pre-change schema refused a mixed plan with a 288,000-byte inline GLB in 20270101T123955584Z-96318-0nns6j. Cancellation also stalled on an unresolved page in 20270101T124328902Z-10653-2yv03c. All 16 retained ZIP source tests passed after the repair in 20270101T124426694Z-14701-bc5ud6. The suite validates the shared plan schema with Ajv, reads the exact ZIP members with fflate, exercises stale-source and oversized-plan refusal, and verifies that the registered shell effect routes the paged media type through snapshot validation. The Block5D registered producer fixture checks compact and segmented plans and exact authored ordinals. Rust syntax for the changed source parsed in 20270101T124251089Z-8041-d3hj5u. Native compilation and execution of that fixture remain pending.


## Segmented retained ZIP plan in installed Chrome

The ticket harness `🧪️block5d-catalog-chrome.ts` and verifier `🧪️verify-block5d-catalog-chrome.ts` exercise the actual browser `deliverSegmentedRetainedZipPlan`, portable catalog picker and byte-file staging with Chrome IndexedDB. A 298,793-byte UTF-8 plan is delivered in 4,096-byte pages; its catalog contains a 221,376-byte inline GLB and a 98,496-byte retained-reference GLB. The producer's plan page source and the stored-file current-revision authority are explicitly mocked. The harness independently checks both ZIP entries with Three's fflate and both content claims with noble BLAKE3, reads the staged byte trees, transfers and retires both holders, checks stale-source abort and corrupted ZIP refusal, and asserts no page errors.

Bun browser bundling passed (run `20270101T124459699Z-16961-jvu5bl`). Installed Chrome verification passed (run `20270101T124505048Z-17224-70282k`): 146 plan pages over success and stale attempts, four retained source reads, two byte-identical staged assets, zero remaining holders and zero page errors. This verifies the actual browser picker and storage path; it does not mount a Rust/WASM Puzzle document or prove a real producer/authority checkout.

The combined retained ZIP, document query and retained byte-range suite passed 23 tests in 20270101T124546054Z-20131-pcmagc. Run 20270101T124558841Z-20936-y5wfdc rechecked the installed Pages receipt and HTTP 200 on all three variant routes. The installed receipt predates the paged plan changes.
