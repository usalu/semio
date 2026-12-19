# Scene-read restore (flow drawing)

## Finding
`🖍️drawing/🔐️scene-read/🦀️.rs` (declared by `🗄️store-and-geometry` as `original_pack_read`) never existed in the worktree, git HEAD or history (`git log -S DrawingPackRead` hits only unrelated commits; `rectangle-pack` was committed in eb2e735fa3c, scene-read never). Reimplemented by reverse-engineering all usages (store, json-bridge, `🖍️draw` plugin text/source, invoke, owner, unit tests, mounted-text composition test).

## Design (all under `🖍️drawing/🔐️scene-read/`)
- `🦀️.rs`: `DrawingReadState {Progress, Ready, Absent, Unsupported}`, `DrawingReadStep`, `DrawingPackRead` (resumable portable rectangle read), shared paid-turn helpers (`turn!`).
- `🔣️wire/`: `RectangleView`, `RectangleStroke`, `encode_/decode_rectangle_projection`, `RECTANGLE_PROJECTION_MAX_BYTES` (512). Schema `🧬️schema/🔣️.json`, language-agnostic cases `🧪️tests/🔣️.json` (canonical wire, ascending keys, refused spellings), cross-checked against `serde_json::Value`.
- `📝️text/`: `TextSceneView`, `DrawingTextDecimal`, `DrawingTextSource` (ArcLease content, handle, owner, epoch), `DrawingTextTransferOutput`, `DrawingTextRead` (binds store identity+epoch on first step, refuses take after epoch change). Fixture `🧪️tests/🔣️.json` (used by the mounted-text test).
- `📝️text/📤️transfer/`: `DrawingTextTransfer` chunked, char-aligned bounded copy with paid close (retire content, then source).
- `🗄️table/🦀️.rs`, `🧪️tests/🦀️.rs`, `🧪️tests/🦀️index.rs`: tests (declared by existing lib/store test modules).
- Store: `DrawingStore.epoch` added, bumped on `dispose_sync`/`retain_sync`.
- Non-portable styling (gradient fill, non-butt/miter/dashed stroke, clip, non-identity transform for rectangles) reads as `Unsupported`.

## Verification
See bottom (filled after runs).
- `repo cargo --store=shared --configuration=prototype -- check -p semio-os-flow-drawing`: Finished, exit 0 (native).
- `... -- test -p semio-os-flow-drawing --lib`: 61 passed, 0 failed (includes new pack-read, text transfer, epoch, decimal, wire roundtrip/refusal, table and index tests).
- Not run: wasm32 targets and the downstream `🖍️draw` plugin / flow engine / puzzle crates (host capacity queue made each run ~30+ min). The crate has no target-specific code. The `🖍️draw` plugin was written against the reconstructed signatures (DrawingTextTransfer step/take/close_step, DrawingTextDecimal write/as_str, TextSceneView literal fields) but not compiled; compile it next.
- Wire format of the rectangle projection and the text fixture were chosen here (originals unrecoverable); `🔣️wire/🧪️tests/🔣️.json` first case matches what the draw plugin unit test expects (rect 0,0,30,10 with black width-1 stroke).

## Downstream chain (follow-up)
Package ids: draw plugin `semio-s-plugin-flow-draw`; flow engine `semio-os-flow` and `semio-framework-artifact-flow-flow`; puzzle engine lives in its own workspace (`✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/.../⚙️engine/📦️packages/🦀️rust/Cargo.toml`, package `semio-s-artifact-puzzle-2d-engine`, use `--manifest-path`; `-p` fails with "did not match any packages"). Two earlier batches were wasted on wrong `-p` ids.
Script `chain-check.sh` (this folder) runs, in order: native check of draw+flow engines; puzzle engine native; wasm32-unknown-unknown for drawing+flow engines; puzzle engine wasm32. Logs in `🗑️generated/{chain,puzzle,wasm,puzzle-wasm}.log`, exit codes echoed as A..D then ALLDONE (task output of the background run).
Status at hand-off: run A was still queued behind the host capacity ledger (memory warden, 1300s+ waiting); no result yet. wasm32-wasip2 not yet attempted.

## Downstream chain results
- C `check --target wasm32-unknown-unknown -p semio-os-flow-drawing -p semio-os-flow -p semio-framework-artifact-flow-flow`: exit 0 (linker xcrun cache warnings only).
- A: failed only because `semio-s-plugin-flow-draw` is not in the root workspace (own workspace at `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/Cargo.toml`). Re-run A2 (`-p semio-os-flow -p semio-framework-artifact-flow-flow`, native) gave "Tool execution failed: never" from the capacity gate (host starved), not a compile error; not re-run.
- E draw plugin (`--manifest-path` its own workspace): blocked, "Cargo.lock cannot be refreshed: crate tinyvec_macros cannot be resolved".
- B/D puzzle engine (`◻️2d` workspace): blocked, "crate geo cannot be resolved". `geo 0.31` is only a `[dev-dependencies]` test oracle (allowed by CLAUDE.md) and is already in that Cargo.lock; the failure is registry/vendor availability on this host (offline), not a manifest defect, so the manifest was left unchanged. Same class as tinyvec_macros: standalone workspaces need their registry crates fetched/vendored by the host.
- wasm32-wasip2 not attempted.
