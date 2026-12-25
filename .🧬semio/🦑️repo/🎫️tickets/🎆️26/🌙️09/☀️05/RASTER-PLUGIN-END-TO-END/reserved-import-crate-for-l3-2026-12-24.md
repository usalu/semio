# 🧩️ `🎞️reserved-import` as its own crate (for l3, prepared by reading; nothing changed or compiled)

State 2026-12-24: l3 has **not** split it (`✏️editor/🦀️.rs:27-28` mounts it, `:42` glob-uses it). Why: editor `lib-test` is over the byte limit (8,814 in l2n) and the module's inline test (11,332 bytes) uses private fields.

## Target
`✏️editor/🎞️reserved-import/📦️packages/🦀️rust` = `semio-s-artifact-raster-raster-reserved-import`: `🦀️.rs`, `📂️file`, its tests; `🪜️base64` stays the `…-import-ingress` crate below it.

## The one obstacle
Both files are written against `EditorApp<RasterPlayApp>`, and `RasterPlayApp` lives in the editor (`🖥️app/🦀️.rs:178`). The editor will depend on the new crate, so the crate cannot name it; moving the type down is no way out (`impl ArtifactEditor for RasterPlayApp` would break the orphan rule). So the job and factory become generic: `RasterImportJob<A>`, `RasterPngFileJobFactory<A>`, `build::<A>`, with `A: ArtifactEditor<Snapshot = RasterSnapshot, Command = RasterCommand, Mutation = RasterMutation, Config = RasterConfig, …>`; the editor instantiates them with `RasterPlayApp`.

## What the module takes from the editor, and where it must come from
| Item | New home |
| --- | --- |
| `RASTER_INTERACTION_DOMAIN`, `RASTER_INTERACTION_GRANULARITY`, `RASTER_RETAINED_PAYLOAD_SCHEMA` | a crate below the editor (session/config), re-exported by the editor |
| `commands::import_png::{JSON_PREFIX, MAX_PAYLOAD_BYTES, base64_offset}`, `RasterCommand` | already in the command crates |
| `config::RasterConfigMutation` | config crate |
| `create_raster_app` (inline test) | test takes a manifest from a companion fixture crate |

## What the editor takes from the module (must become `pub`, which is the crate's API, not a widening for a test)
`RASTER_IMPORT_TOOL_ID`, `RasterImportJob`, `file_import::{RasterPngFileJobFactory, build, RAW_BYTES, proofs, placement::{resolve, rows}}`, the retained proofs.

The inline test `original_reserved_wrapper_imports_real_media…` drives the real app; it moves to the editor's `🥣️documents` companion. The three small ones stay with the crate.
