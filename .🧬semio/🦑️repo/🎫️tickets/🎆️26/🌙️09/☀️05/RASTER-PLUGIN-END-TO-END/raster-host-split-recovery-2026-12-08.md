# Raster Host Split Recovery (2026-12-08)

Status: files recovered; compile verification BLOCKED by a peer's in-flight workspace edit (see Verification).

## Source of the recovery

The split agent never used Write or Edit on these files. It wrote them through Bash heredocs and `python3` replace scripts. They are in subagent transcript `/Users/ueli/.claude/projects/-Users-ueli-Documents-semio/9086b38b-e430-46e2-9bed-9fb174d8db93/subagents/agent-ab6c53e70753bd719.jsonl` (tool-use lines 85, 108, 112, 490) and in the main transcript `9086b38b-...jsonl` (line 7105, a later import fix by the parent). All commands were replayed in order:

| Step | Transcript line | Effect |
|---|---|---|
| navigation root + Cargo.toml | agent-ab6c... 85 | lint allows, `extern crate` aliases, `$crate::navigation::` to `$crate::`; created navigation Cargo.toml |
| pixel-pipeline root + Cargo.toml | agent-ab6c... 108 | created both files (modules had already been widened to `pub`) |
| `RasterPreviewSeed` re-export | agent-ab6c... 112 | `pub use ...paint_stroke::PreviewSeed as RasterPreviewSeed;` |
| import fix | main 7105 | `empty_vec`, `raster_exact_string_from_parts`, `RASTER_MAXIMUM_NESTED_DEPTH`, `RASTER_OWNED_FIELD_BYTES` imports |
| unused-extern cleanup | agent-ab6c... 490 | dropped `dsl`/`schema` externs, `use protocol::{Mutation, OpBinary}`, `admit_clone`, `record_clone`; `std::mem::size_of` to `size_of` in navigation |

No later edits to these four files were found in any transcript (searched every Bash, Write and Edit input for `pixel-pipeline` and navigation paths). The `pub(super)` widening, `copied_points` cfg removal, host root edit and mutation-candidate re-export were already on disk and were left untouched.

## Recovered files (all under the host owned dir)

- `🔲️pixel-pipeline/🦀️.rs` created (absent).
- `🔲️pixel-pipeline/📦️packages/🦀️rust/Cargo.toml` created (absent).
- `🧭️navigation/📦️packages/🦀️rust/Cargo.toml` created (absent).
- `🧭️navigation/🦀️.rs` was the pre-split version (3 `$crate::navigation::` paths, no lint allows); re-applied the split edits.

The final navigation externs are `protocol` and `store` only. Any Cargo.toml dependency edits made after the creation commands would show as compile errors and could not be checked yet.

## Verification

`repo cargo ... check` was run (`🗑️generated/recover-check-1.txt` to `recover-check-3.txt`). It fails at manifest loading, before compiling anything:

1. `stdio/.../🔊️audio` and `stdio/.../🌊️flow/👥️member` crate directories were absent but tracked in HEAD. I restored the tracked HEAD files with the ticket's `restore-absent-crates.py` (never overwrites an existing file; log in `🗑️generated/restore-run-3.txt`, list in `🗑️generated/restored-for-check.txt`).
2. The root `Cargo.toml` (modified 09:54 today by a peer) now lists `🧰️framework/🔨️modules/📁️filesystem/👁️watch-policy/📦️packages/🦀️rust` as a member. That crate is not in HEAD, and its directory has only `🌳️roots`, `🧪️tests`, `🧬️schema`, `🟦️.ts`; no `Cargo.toml` appeared during a roughly 8 minute wait. Cargo reports `failed to read .../👁️watch-policy/📦️packages/🦀️rust/Cargo.toml`. This is the peer's in-progress work, so I did not touch the root manifest or invent the crate.

Not run: the check for pixel-pipeline, navigation and host, and the dependents (viewer, editor-modes edit crate, editor-commands). Rerun once the watch-policy manifest exists:

`SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check --manifest-path "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml" -p semio-s-artifact-raster-raster-host-pixel-pipeline -p semio-s-artifact-raster-raster-host-navigation -p semio-s-artifact-raster-raster-host`

## Changed files

- Created: the three files above, plus 185+ tracked files restored for the stdio audio crate and the flow/member crate (listed in `🗑️generated/restore-run-3.txt`).
- Edited: `🧭️navigation/🦀️.rs`.
