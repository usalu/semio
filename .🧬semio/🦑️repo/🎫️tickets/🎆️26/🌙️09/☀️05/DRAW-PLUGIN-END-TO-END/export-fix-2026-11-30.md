# Draw export defects: root causes and fixes (2026-11-30)

Read-only analysis plus edits; nothing was compiled or run (coordinator compiles serially).

## 2. Native laws

### 2a. Returned-read pump (`original_export_read_returns_under_exact_physical_grants`, `original_export_blocked_font_reservation_returns_to_the_same_caller`, `drawing_owned_serializer_original_routes`, `drawing_owned_cad_text_and_json_routes_emit_independently_readable_bytes`)
Root cause (confirmed by the w2 pump print and `returned-read-pump-2026-11-29.md`): `StoreOwners::snapshot_read_retirement_demand` quoted `{capacity: size_of::<ArcRootRetirement>(), depth 2, copy 0}`, but the admission it funds (`ArcRootRetirement::admit`, `retained_clone_grant_admits(grant, admission_demand())`) also requires `copy_bytes` of about 2.7 KiB. A caller funding exactly the quote got a silent `Progress(default)` forever (indistinguishable from "nothing to do"), so `returned_snapshot_read_count()` never drained.
Fix (already present in the tree at 01:04, verified against current source and bounds `P: Send + Sync + 'static`): the quote is derived from the admission's own `admission_demand()` with `depth.max(2)`:
`🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/🏗️store-owners-retained-reads-and-retirements/🦀️.rs` (`snapshot_read_retirement_demand`). I did not touch it.
Test changes (mine): removed the `[returned-pump]` / `[work-close]` / `pump_trace` instrumentation and the `static TURN` counter; added to both `pump_returns` copies a fail-fast `assert!(owner.is_some(), "the quoted retirement demand must fund the admission of a returned read")` on the admission turn, so a future quote that cannot fund its own admission fails at turn 0 instead of after 100000 silent turns.

### 2b. `drawing_compressed_png_original_funding` (`owner.terminal_is_empty()` at `🚪️io/🧵️write/🦀️.rs:48`)
Separate root cause (not a returned read): test helper `physical_close` chose the retirement body from `next_copy_byte_demand()` with no body hint, i.e. body 0, which `Collection<u8>::next_demand` turns into `count = 1`: one byte of the raster plane per turn (9 bytes quoted copy). The 2048x2048 plane (about 16.7 MB) needs far more than the loop cap of 2,000,000 iterations (each iteration runs two observed turns; w2 showed 3756 s wall), so the loop ends with the owner not terminal.
Fix: `physical_close` now retires page by page: `let body = PAGE;` (3072, defined in the same file) and quotes `owner.next_demand(body)`, still funding exactly the quote. About 5.5 thousand turns for the plane. File: `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧵️write/🦀️.rs`.
Caveat: no run; if the law still fails, the next suspect is the cold/ladder quote of `PngEncodeOwners` (derive) rather than the loop bound.

## 3. SVG rgb, DXF/DWG/TXT/JSON availability (verified from current source)
- SVG writer: Rust `rgb()` rounds and clamps to integer 0..255 and is the only color emitter (fill, stroke, gradient `stop-color`); TypeScript twin `channel()`/`color()` identical. Complete.
- Editor `exportDocument` declares png, pdf, svg, dxf, dwg, txt, json consistently in: media table (`🧵️export/🦀️.rs:34-40`: png image/png, svg image/svg+xml, pdf application/pdf, dxf image/vnd.dxf, dwg image/vnd.dwg, txt text/plain, json application/json), schema enum, `ExportProducer::initialize` format check, owned factories (PNG/SVG/PDF/DXF/DWG/TXT/JSON), TS io descriptors (`🚪️io/🟦️.ts`, all targets), and manifest select options with en/de labels (`🛂️manifest/🦀️.rs:~389-396`). Complete.
- Archive: separate shell command `exportArtifactDocument`, passing in the browser (not part of this enum).
- Viewer: declares no `exportDocument` (read-only app, `👁️viewer/🎮️commands` empty); only the shell archive export is available there. Parity gap, unchanged and by design of the retained export factory (no code change).

## 1. Browser PNG / importSvg stall: NOT root-caused
Current source shows no quote above the browser turn grant (`INTERACTIVE_COMPONENT`: items 64, copy 1 MiB, capacity 16 MiB, release 1 MiB) for the journey sizes (200x200, 321x123). Native laws only run a 2x1 PNG, so a mounted native law at the browser grant with a 200x200 raster is the missing evidence. Observations to carry into the next run:
- Release grant is 1 MiB: a default 1024x1024 PNG (artboard absent) has a 4 MiB plane that cannot be released in one step if the ladder quotes the whole capacity; 2048x2048 also exceeds the 16 MiB capacity (19,007,840). Unfundable sizes must fail typed, not silently (P1-P7 of `unfundable-demand-2026-11-24.md` still unapplied).
- The `background` phase of the owned PNG job burns one fuel per pixel (`cx.consume_fuel(1)` per 4 bytes) when `transparent=false`: 40k fuel at 64 items/turn is hundreds of turns; with a host turn of about 10 ms that is seconds, not 280 s, but it is a throughput hazard worth batching.
- The returned-read quote fix (2a) removes one silent-yield source in the maintenance ladder (`plugin_grant_funds` against a copy-less quote) and may unblock later exports after an earlier export, but does not explain the first PNG/importSvg stall (`prod=false` before any returned read exists).
Next evidence needed: gate diagnostic from `worker-admission-analysis-2026-11-29.md` section 4 (should_yield / clock / grant per stage entry), then a mounted-editor law running PNG at the browser grant.

## Changed files
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧵️write/🦀️.rs` (physical_close body)
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/🦀️.rs` (instrumentation removed, admission assert)
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🧪️tests/🔬️unit/🦀️.rs` (instrumentation removed, admission assert)
- Verified unchanged but relevant: `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/🏗️store-owners-retained-reads-and-retirements/🦀️.rs` (quote fix by a peer).

## Tests to run
- package `semio-s-artifact-draw-drawing-editor` (editor export unit tests): `export_work_tests::original_export_read_returns_under_exact_physical_grants` (verify the exact path filter; the module is `export_work_tests`).
- package `semio-s-artifact-draw-drawing-write`: `drawing_owned_serializer_original_routes`, `drawing_owned_cad_text_and_json_routes_emit_independently_readable_bytes`, `drawing_compressed_png_original_funding`, `original_export_blocked_font_reservation_returns_to_the_same_caller`.
- Store regression for the quote change: package `semio-os-store-tests-02` returned-read laws (`store_close_waits_for_a_live_snapshot_read_then_retires_its_returned_owner`, `store_close_releases_a_returned_read_before_its_displaced_root`).
