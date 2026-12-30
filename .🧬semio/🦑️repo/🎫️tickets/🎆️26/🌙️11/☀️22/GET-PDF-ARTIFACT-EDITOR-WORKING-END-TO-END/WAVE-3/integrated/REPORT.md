# 🧩️ Wave 3, integrated (2026-12-24)

`T` = the ticket folder. `W` = `T/WAVE-3/integrated`.

## Files

| File | Content |
| --- | --- |
| `W/wave3.patch` | Recovery 2-5, photos 1-9, speed 1-3, signatures (2), content 1-3, compile fixes, lock edges |
| `W/slim-app.patch` | Slim PDF 1.7 editor component (crate, hub workspace and lock, variant, site build) plus its missing test dependency |
| `W/slim-profile.patch` | Compile-profile change. Separate: land only while no other build runs; it forces a full recompile |
| `W/land-wave3.py` | `check`, `apply`, `revert` take wave3 and slim-app; `check-profile`, `apply-profile`, `revert-profile` take slim-profile |
| `W/check-held.sh` | One cargo command on the integration copy through the gate, 3072 MB reserved |

## Compile state (round 3 on the copy, 2026-12-24 about 22:25)

- All product libraries of the PDF workspace (109 members) and the slim component library compile. Every member has compiler metadata written since 19:00.
- Four test targets failed; all fixed by reading, **none of the fixes compiled yet**: `cleaned_save` path (native-save original tests), `semio-framework-async` dev-dependency (slim component), unlinked crate names and one borrow error (page editor tests), `mutation_bridge` import (schema-4 reference tests). The first and last were faults already in the live tree.
- **No test has run.** Run from the live tree after landing: the test compile, then signatures, photos, save, resource names, page extraction.

## Features

| Feature | Library compiles | Tested | Unproven |
| --- | --- | --- | --- |
| Picture fit, view memory, presentation | yes (TypeScript checked) | bun: raster-fit, view-memory, presentation | running app |
| Extract all images, paged image downloads and exports | yes | none | all behaviour |
| Photos at full quality | yes | bun: photo-passthrough, image-limits, media-intake | Rust laws; validators on PDFs written by this code; about 240 parts in one edit under 8 MiB |
| Speed and hostile names | yes | none on this stack | Rust laws; browser |
| Certified saves, signature check progress | yes | none | all behaviour, signature crate tests included |
| Document comparison | yes | none | follow-up action reaching the view; highlight |
| Alternative text, accessibility check | yes | none | panel; survival through both save routes |
| Arabic in font files | yes | none | embed path end to end |

## Registration rules (checked by reading)

- Factory registration (`bounded-proof-and-factory-registry`): document schema, controller and tool keys match exactly; one publication contract per tool id, none empty, `HostOnly` alone; factory migrated; no tool id registered twice.
- The PDF editors derive tool ids, contracts and proofs from the same three lists (`tools` publish `Artifact`, `host_tools` `HostOnly`, `transient_tools` `Transient` and `Presence`), so the sets match by construction. No list has a duplicate; the roster equals the lists plus `import-local-image`, which its own factory registers.
- New tools: `compare-pick`, `compare-document`, `set-alt-text` are `tools` (`set-alt-text` mutates; the two others only emit host effects); `show-comparison`, `go-to-change`, `check-signatures` are `transient_tools`. No new `HostOnly` tool.
- Exports, "All images" and paged downloads add no tool id and emit no mutation. View memory and presentation only replay existing actions. Photo insert keeps its factories and lanes.
- App definition (`try_build_definition`): new window kinds have unique ids and body keys, labels in English and German; no new key binding.

## Gate before every wasm build

From the live tree, through the gate:

```sh
sh "$T/cargo-gate.sh" pdf-registration test --manifest-path "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml" -p semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests -- registered_pdf_page_edit_publishes_and_undoes_redoes --test-threads=1
```

It builds the real 1.7 editor app, so definition build and factory registration run. It needs about 6.4 GB for the test unit (seen in the check), above a 3072 MB reservation: the grant has to grow or the machine has to be free. It does not cover the slim `plugin()` assembly; the slim `descriptor_is_fresh` test assembles it but creates no app instance. It has not run.

## Stored and wire formats that change

- **PDF image source graph** (inside stored documents): object type `SemioPngSourceV1` becomes `SemioImageSourceV1`, parts hold raw bytes instead of hex text, new kinds for gray and JPEG. A document stored in the browser with a paged PNG inserted before wave 3 still loads; the image then fails to resolve at preview or save. There is no version check at load, so no notice appears.
- **View transient** (`set-view`): new field `comparison`; the command roster gains six ids. Ephemeral.
- **View memory**: new browser local storage entry; nothing old to read.
- The snapshot schema and the document archive format are unchanged.

## Build for the browser, after landing

`T/WAVE-3/slim/build-slim.sh` through `gate-run.sh` (steps in `T/WAVE-3/slim/REPORT.md`; it needs both patches for the small size, and set `PDF_BUILD_MEGABYTES=3072`). `T/wasm-pdf-held.sh` builds the two unslimmed components. New window kinds and actions may need the descriptor regenerated; staging covers it.

## Conflicts resolved

- `Canvas2dHost`: `textEdit` memoised, view memory and presentation kept.
- `🪟️windows`: retained document moved to `PagedCanvasMemo`, the view memory and presentation layers kept.
- View actions, command rosters, `transient_tools`, window bodies, retained work selection: union of signatures, comparison and accessibility. View action arrays are 53, 24, 53.
- The speed lane later regenerated speed 1 and 3 on the recovery stack with the same resolution.
