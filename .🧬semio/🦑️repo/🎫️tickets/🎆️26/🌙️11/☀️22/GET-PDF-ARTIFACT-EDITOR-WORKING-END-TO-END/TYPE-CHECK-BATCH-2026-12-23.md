# 🔎️ Type check by reading: the unchecked part of the batch (2026-12-23)

Scope: `hardening.patch` to `signatures.patch` in `STEPS` order, plus the files signatures mounts. No cargo, no build, no tsc.

## Errors found and fixed

1. `…/📖️pdf/…/✏️editor/📄️document/🚨️faults/🦀️.rs`, line 77: `const ALL: [PdfFault; 61]` holds 63 entries (E0308).
   - Cause: `FEATURE-PATCHES/5-font-file.patch` adds `FontFileUnusable` and `FontEmbeddingForbidden` but keeps the length that the image-limits step set.
   - Fix: one hunk added to `5-font-file.patch`, `61` to `63`.
   - After the fix: `land-batch.py check` passes (22 patches, 244 files) and the patched file parses.

No other certain error was found. No behaviour was changed and no test was touched.

## Lock files that must change (not edited; a `--locked` build stops on these)

- `📖️pdf/Cargo.lock`, `🗒️note/…/🗒️note/Cargo.lock`, `🌎️hub/Cargo.lock`:
  - new package `semio-s-artifact-stdio-pdf-signature` (depends on `semio-framework-hash`, `semio-s-artifact-stdio-pdf-graph-projection`, `serde_json`; `…-pdf-inferences` is optional);
  - `…-page-editor-panels`: add `…-pdf-io-export`, `…-pdf-signature`;
  - `…-page-editor-interaction`: add `…-pdf-io-export` (dev-dependency);
  - `…-page-editor-paint`: add `semio-font-anta-latin-regular`, `semio-font-kelly-slab-latin-regular`, `semio-font-share-tech-mono-latin-regular`.
- Root `Cargo.lock`: `semio-renderer-wgpu-frame-actions` needs `semio-renderer-wgpu-scene-render`.

## Doubts that only a compiler can settle

- `signature` crate without the `signing` feature: possible dead-code warnings. Workspace lints only warn.
- `🖼️page-picture`: the `lay` closure holds `visited` mutably while an early `return visited` reads it. This should pass NLL.
- `3-custody-host-grant`: `WasiCtxBuilder::preopened_dir`, `DirPerms`, `FilePerms` were not checked against the wasmtime-wasi source.
- `🧳️carry-export`, `📖️page-spread` and other new tests: only argument counts, struct fields and imports were checked.

## Notes (not compile errors, not changed)

- `👁️viewer` registers the signatures window kind, but `👁️viewer/🎭️modes/👁️view` lists no `pdf.signatures` in its layout stacks. The viewer may never show the window.
- `✏️editor/🖼️page/🔏️signatures/🖊️signing/🦀️.rs` is mounted nowhere. It names `PdfFault::Sign*` variants that do not exist, so mounting it as it is would fail.

## What was checked

Mechanical, over the patched view (live tree with the batch files on top):

- Function arity: 430 function names whose signatures changed, all calls in the PDF tree and batch files. All hits were parser or same-name artefacts.
- Struct literals and patterns without `..`: 66 changed struct names. All hits were same-named enum variants.
- Fixed-length array literals in batch files: 1 error (above).
- Newly used `semio_*` crates against `Cargo.toml`: 182 changed or new `.rs` files. New `use` names exist. No private item is used across crates.
- Path dependencies in changed `Cargo.toml` files resolve.

Read:

- Signature crate without `signing`: root, `der`, `digests`, `numbers`, `keys`, `cms`, `certificate`, `file`, `verification`, `changes`, both unit test files; the signatures window and its mounts.
- Exhaustive matches: `ViewIntent` (`reduce_view`), `GestureKind`, `PdfFault`, the signature enums.
- `reference-translation`: `Translation`, export, encode, graft and stream borrow sites, `MINTED`, `UNUSABLE_GENERATION`, admission.
- `hardening`: filter limits, predictor and CCITT return types, decoded stream, JBIG2 signature changes (diff only).
- `text-selection`: the new Rust module, wgpu touch claim and canvas touch (including the wasi `serde` gate).
- Feature patches 1 to 7, page tools (stamps, drawing, tool settings, tool rows), page spread (`PageSheet`, `page_rects`).

## Not checked

- `pkcs12` and `signing` of the signature crate (feature off, no product crate enables it).
- TypeScript changes of the patches (only relative named imports were matched).
- Most test bodies, fixture data, and the `hardening` JBIG2, CCITT and lift bodies beyond the diff lines.
- Steps before `hardening`.
