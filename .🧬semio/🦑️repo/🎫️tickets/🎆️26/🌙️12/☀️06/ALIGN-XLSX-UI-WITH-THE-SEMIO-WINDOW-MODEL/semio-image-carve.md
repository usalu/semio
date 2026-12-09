# Split-app-fleet carve of the stdio semio and image aggregates (2026-12-08)

## Root cause

- `semio_hub_stdio_semio` (`🧩️extensions/🧿️semio/🦀️.rs`) and `semio_hub_stdio_image` (`🖼️image`) each held one `dyn_enum_close!` enum with every app inline (semio 38 `VcsArtifactApp<EditorApp|ViewerApp<..>>` variants, image 22) plus one `plugin()` that registered every app through the generic `editor::<..>` / `viewer::<..>` builder calls.
- One rustc unit therefore monomorphised the whole plugin-app dispatch (about 160 methods per variant) and the instance runtime of every app: about 9.9 GB resident (warden `local-unit` cap 9830 MB, cancelled at 9866 MB for semio and 9850 to 9941 MB for image).
- The repo already had the mechanism (xlsx, docx, pptx, idml, pdf, text): the composition owner authority (`🧩️composition/🔣️.json`) names `appLibraries`, the generator (`🧩️composition/🟦️.ts`, `prepareStdioComposition`) emits one app-dispatch library and one registration library per dialect, and the extension enum becomes a thin enum over the library enums.

## Design

- Each extension owner gets `appLibraries`: semio 19 (one per dialect: brep, drawing, graph, kit, mesh, object, table, text, animation, any, audio, cad, document, flow, image, model, presentation, value, video), image 6 (png, jpg, bmp, tiff, gif, svg).
- Per library: `🗃️apps/<dialect>/🦀️.rs` (enum `StdioXApps` with the dialect's editor and viewer) plus `🪪️registration/` (generic registration and `AppCreate` types, compiled in their own unit). The extension lib only holds `enum StdioSemioApps { StdioSemioBrepApps(..), .. }` and `plugin()` calling the non-generic registrations.
- Behaviour is identical: the same apps register in the same order; only the compile units are cut. Descriptors differ only by the new `AppDefinition.scopes` of the other agent (the reason they were stale).
- Files were scaffolded with `semio-image-carve-scaffold.py` (authority, 50 Cargo manifests, hub workspace members, `📋️build-owners.json`) and the Rust sources and dependency regions were written by the real generator (`carve-prepare.ts`, `prepareStdioComposition` for `stdio-semio` and `stdio-image`, run under the repo's pinned bun).

## Measured footprints (rustc resident peak, host test profile, sampled once per second, `-Zthreads=1` only for the aggregate)

| Unit | Before | After |
| --- | --- | --- |
| `semio_hub_stdio_semio` | 9866 (cancelled by the warden at the cap) | 2061 |
| `semio_hub_stdio_image` | 9850 to 9941 (cancelled) | 906 |
| largest new app library: `semio_hub_stdio_svg_apps` | n/a | 2873 |
| `semio_hub_stdio_jpg_apps` | n/a | 1803 |
| largest semio app library (`document_apps`) | n/a | 1740 |
| registration libraries | n/a | at most 1126 |
| `semio_hub_stdio_semio_component` / `semio_hub_stdio_component` (test) | n/a | 1388 / 2002 |

No unit exceeds 3 GB, far below the 5 GB goal and the 9830 MB cap. Raw sampler output: `🗑️generated/carve/peak-final.txt` (deleted at the end).

## Carving entries (`🏔️ceiling/🧬️schema/🔣️.json`)

- `semio_hub_stdio_semio|host`: 4851 / 5336 became 2061 / 2267 (budget is measured plus 10 percent).
- New: `semio_hub_stdio_svg_apps|host` 2873 / 3160, `semio_hub_stdio_jpg_apps|host` 1803 / 1983, family `semio-app-libraries` (`semio_hub_stdio_semio_[a-z]+_apps`) 1740 / 1914. These are the units above the 1536 library ceiling.
- The image aggregate peaks at 906, below the ceiling, so it needs no entry. The unit-ceiling law's message text was updated (`🧢️unit-ceiling/🟦️.ts`).
- The warden cap, grants and guards were not touched.

## Descriptors regenerated (all 11)

Flow: `SEMIO_DESCRIBE_EMIT_DIR`, copy `🔣️.json` and `🛂️.descriptor.semio` over the committed pair, confirm with `descriptor_is_fresh`. Emit runs failed stale by design, every confirm run is green:

`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` for semio, image, component, binary, office, media, mesh, bim, pdf, cad and text (logs `🗑️generated/carve/semio-run2.log`, `rest.log`, `rest2.log`). Some first attempts ended with SIGTERM (exit 143) while compiling, from outside the job (no warden cancel record, no guard abort); the retry succeeded.

## Hub `editor_catalog`

See the result line at the end of this file.

## Files changed

- Authority and manifests: `🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json`, `🌎️hub/Cargo.toml`, `🌎️hub/Cargo.lock`, `📋️build-owners.json`.
- New crates: `🌎️hub/🧩️compositions/🗄️stdio/🗃️apps/{📷️png,📸️jpg,🪟️bmp,🖼️tiff,🎞️gif,🎨️svg}/` and `🗃️apps/🧿️semio/<19 dialects>/` (each `🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml`, `🪪️registration/🦀️.rs`, `🪪️registration/📦️packages/🦀️rust/Cargo.toml`).
- Regenerated extensions: `🧩️extensions/🧿️semio/{🦀️.rs,📦️packages/🦀️rust/Cargo.toml}`, `🧩️extensions/🖼️image/{🦀️.rs,📦️packages/🦀️rust/Cargo.toml}`.
- Descriptor pairs (`🔣️.json`, `🛂️.descriptor.semio`) of the 11 hub components.
- Ceiling: `🏔️ceiling/🧬️schema/🔣️.json`, `🧢️unit-ceiling/🟦️.ts`.
- Ticket tooling: `carve-prepare.ts`, `carve-peak.sh`, `carve-descriptor.sh`, `carve-cargo.sh`.

### editor_catalog result

`cargo test -p semio-hub-stdio --test editor_catalog` does not reach execution: `error: could not compile semio-hub-stdio (test "editor_catalog") due to 19 previous errors`, EXIT 101. Every error is in the test source itself (`🧪️tests/✏️editor-catalog/🦀️.rs`), against framework APIs that moved under it: `cannot find pack in semio_os_kernel` (E0433, line 4), `unresolved import semio_plugin::app::EditorSurfaceApp` (E0432, line 6), `initial_snapshot` and `record_spec` not found on the editor type parameter (E0599, lines 111, 252, 266) and mismatched arguments (E0308, lines 99, 117). None mentions the carved crates; the whole fleet including the new app and registration libraries compiled up to the test crate (first attempt aborted at the 12 GiB disk floor and was retried after deleting build outputs). The test needs its own update to the current framework API; it was not touched here (out of scope, another agent's API change). Not verified: the test's behaviour.
