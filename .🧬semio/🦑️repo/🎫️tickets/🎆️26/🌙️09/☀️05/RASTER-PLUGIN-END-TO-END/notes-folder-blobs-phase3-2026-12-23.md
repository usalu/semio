# Folder blobs before the log, guest blob host (slice S4a, outside the raster crates)

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `R` = `M/📺️renderer/🧑‍🎨engine`, `BF` = `🧰️framework/🔨️modules/📁️filesystem/🫙️blob-folder`. No file under `✏️s/🔌️plugins/🖨️raster` was touched.

## What existed before

- S3a: `BF` crate and `FileBlobStore` over it. The store actor did not use it.
- S3b: `M/🏪️store/👷️worker/🧱️blob-cache` (pinned and cache stores), dev route checks. Still no caller.
- S3c and most of S4b on the hub: envelope `references`, blob wire frames, `🌎️hub/🏗️bootstrap/🔌️document-socket/🫧️blob` with admission. Not compiled or run by me. **The native and TypeScript clients upload nothing** (`ServerFrame::Blob` is ignored).
- Guests: `blob-load` / `blob-write` were already effects and `host-async` imports of `world actor`. **No host served them**: native `Effect::Blob*` was dropped, and the browser's `blob-page-effect.ts` is imported by nothing, so a guest request never completed.

## Decision: `📜️blob-custody.wit` is not wired

It declares types only (no function), describes a leased 8 KiB paged protocol, and the poll-backed runtime refuses direct imports (`poll_backed_direct_await_fault`). Raster tiles are at most 65,536 bytes, so the existing effects carry them. The guest interface is unchanged: no channel version change, no guest rebuild.

## Built

- `BF`: `write_content` / `read_content`, `secure` (copies every blob of a tree into the folder, verified, one durable batch; `Missing`, `Corrupt`, `Malformed` refuse), `guest_staging` (`S_DATA_DIR` or the platform data folder, then `semio/guest-blobs`), `mount`, `guest_write`, `guest_read`.
- Native actor: an envelope this replica authored with `references` has its trees copied from the staging folder into `<folder>/.semio/blobs` before any archive that could name it is written; otherwise nothing is written, the folder status is `folder-write-failed` and the normal retry asks again. Remote envelopes are not held back (absent blobs there are pending).
- Native actor, hub binding: a batch with `references` is refused as `local.blob-unsupported` (EN, DE) and withdrawn from the store; it is neither sent nor logged.
- Native guest host (`R/🧱️elements/🌉️ProgramBridge/…/🧳️wasm-program-exchange`): blob effects of a turn are served and completed on the same instance, frames and effects merged.
- Browser guest host (React shell): `🛰️runtime-singletons/guest-blob-effect.ts`, served through the extension completion door; blobs pinned under holder `guest:<plugin>`.
- `TileBlobKind` and `TileLink` derive `Hash`.

A write answers the 64-character lower-case address as bytes; a load answers the raw bytes.

## Files

- `BF/🦀️.rs`, `BF/🧪️tests/{🦀️.rs,🟦️.ts,🧫️fixtures/🔣️.json}`; ticket `blob-folder-fixture.ts`.
- `🧰️framework/🔨️modules/🔲️pixels/🧱️tiles/🔗️links/🦀️.rs`.
- `M/🏪️store/🔄️sync/`: `🧭️backbone-retention-bootstrap-and-command-acks/🦀️.rs`, `🧬️schema/🔣️command-rejection/🔣️.json`, `🧪️tests/🧪️command-rejection/🟦️.ts`; `🖥️native/🎭️actor/{🔌️actor-socket-types-…,🎬️actor-construction-…,📁️actor-folder-persistence-…}/🦀️.rs`; `🖥️native/📦️packages/🦀️rust/Cargo.toml`.
- `R/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/{🦀️.rs,📦️packages/🦀️rust/Cargo.toml}`.
- `R/🧱️elements/🔌️PluginRuntime/`: `🛰️runtime-singletons/guest-blob-effect.ts` (new), `🧪️tests/guest-blob/🟦️.ts` (new), `🪢️handle-scope`, `🚚️handle-turn-drive`, `🧩️module-loader`.
- Notice: `🪢️wire-contracts/🟦️.ts`, `🌐️i18n/🤝️collaboration/🟦️.ts`, `📚️I18n/🟦️.tsx`, `R/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx`, wgpu `🗨️chrome-overlays-and-tour/🦀️.rs` and `📖️shell-vocab/🏠️host-conflict-and-plugin-vocab/🦀️.rs`, both `🧫️command-rejection` fixtures.

## Verification

Ran, with real results:
- `cargo test -p semio-framework-blob-folder`: 8 passed, including a stop injected at every write step between blob and log, missing and wrong-hash blobs, and the write/read round trip. Run before two later edits to that crate's tests (path shortening, no logic) and before `guest_staging`, `mount`, `guest_write`, `guest_read` were added; those four compiled in the check below and have no test of their own.
- `cargo check -p semio-os-store-sync-native` (with `semio-os-store-sync`, `semio-framework-pixels-tiles`, `semio-framework-blob-folder` as dependencies): passes. Library only, no test targets. Three earlier attempts failed outside my files: one in another session's unsaved-state edit of `semio-os-store-engine-live`, two with rustc exit 1 and no diagnostic (`semio-framework-value-shared-utf8`, then `semio-os-directory-check-in`) that did not repeat.
- Bun: blob folder test 3 passed, including the files the Rust test had written, read back with `@noble/hashes`; `PluginRuntime/🧪️tests/guest-blob` 2 passed; `host-custody.test.ts` 2 passed.
- `tsc` over the module loader, guest blob test and blob folder test: no error in touched sources; only the missing `bun` and `node` types in test files with the ad hoc config.

Not compiled: `semio-renderer-wgpu-program-exchange`, the shell window-actions crate, `semio-renderer-wgpu-shell-vocab`.
Not run: the command-rejection tests of the store and the shell (vitest; `bun test` registers none) and the new test files are in no Nx target.

## Not verified, and limits

- No wasm guest ran a blob round trip; the Rust and TypeScript round trips start at the host functions.
- The actor itself has no test: the ordering rule is tested on `BlobFolder::secure` with a generic tree, not on image trees through a running actor, and the shared-space refusal has no run test.
- A document archive the store hands over (`LocalDocumentArchive`) carries no `references`; it is covered only when the edit's envelopes reached the actor first.
- Images still unsecured when a process dies are forgotten; the edit was not written either.
- `secure` runs on the actor's turn, without cancel or progress (one file per new blob, each flushed). A large import should pre-write them in chunks.
- The wasm (wgpu web) shell and the browser Store worker: no guest blob host in the wgpu web target; the browser hub relay does not refuse `references`; pinned guest blobs are never acknowledged; browser folder documents do not send blobs to the dev route.
- Extension actors' and jobs' blob effects are not served natively.
- `guest_read` also reads any open document folder of the process: a guest that knows an address can load it.
- A client still withdraws a batch the hub answers with `sync.blob-missing` (`handle_ack`), which the protocol says it must not. Unreachable while references are refused.

## Next steps for switching raster to tiles

1. After the build rounds: compile `semio-renderer-wgpu-program-exchange`, the shell window-actions crate and `…-shell-vocab`, rerun the blob folder tests, run the os and renderer vitest suites (command rejection).
2. Raster mutations that name an image implement `Mutation::references()`; without it nothing is secured.
3. Guest side: the materializer's host blob interface calls `host.blob_write(media_type, tile)` / `blob_load(address)`; write tiles, nodes, root and await all receipts before returning the mutation.
4. Apply `step-d-asset-accessor.patch`, then S7 by the switch plan; readers handle "pending".
5. Two-window check in a local folder: import, paint, reopen; delete one blob file and see the pending state.
6. Before shared spaces accept images: client upload (`BlobQuery`/`BlobPut`) in the native actor and browser worker, retry instead of withdraw on `sync.blob-missing`, then remove the `local.blob-unsupported` refusal.
