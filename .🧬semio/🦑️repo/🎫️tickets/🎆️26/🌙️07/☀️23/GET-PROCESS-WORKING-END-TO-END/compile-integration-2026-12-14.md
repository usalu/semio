# Compile integration, 2026-12-14

STATUS: GREEN

Process3D workspace: `repo cargo --store=shared --configuration=prototype --parallelism=2 -- check --workspace --tests --keep-going` exits 0 (log `🗑️generated/compile-integration-p3d-7.log`). Warnings only. Tests were not run.

## Errors found, root causes, fixes
| # | error | root cause | fix |
|---|---|---|---|
| 1 | `mismatched closing delimiter` in `sqlite/🛠️projection/📐️measures/📖️read/🦀️.rs` | the measure read split dropped one `}` (the `else { match ... }` block was unclosed) | added the missing closing brace |
| 2 | E0425 `text` not found (5x) in the same file | `text` stayed private in the projection root after the read half moved to a child module | `pub(crate) fn text` in the projection root, imported in the read module |
| 3 | E0061/E0308 (66x) in model `snapshot/🧮️semantic` | the glob `use super::*` picked the snapshot root's `text(row, index, c)` instead of the `text(&FieldValue)` helper that moved to sqlite-cells | explicit import of `text` from sqlite-cells |
| 4 | E0425 `BoundingBox`, `point_in_pose` in kernel-replay `🧠️evaluation` | the moved file lost its imports from the bounds and tree modules | `use crate::bounds::point_in_pose` and `crate::tree::BoundingBox` |
| 5 | E0117 orphan impl `OriginalArtifactEditorBirth for Process3dPlayApp` in the editor | the play app moved to the play crate, the impl stayed in the editor | the whole `🌱️initialization` module is now declared by the play root through `#[path]` (file unchanged in place); the editor re-exports via `pub use play::*` |
| 6 | E0507 in editor test `contributions-and-examples` (2x) | `rendered_config()` returns an `Arc`; the test moved a `String` out of it | `.clone()` |

The earlier reported 40 errors in `process3d-modes` no longer occur after the workspace-placement split.

## Source budget
Play grows by about 9 KB (initialization), from 25% headroom to about 21%; still under 262144 bytes.

## Changed files
- `.../process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/🛠️projection/🦀️.rs`
- `.../🛠️projection/📐️measures/📖️read/🦀️.rs`
- `.../🚪️io/🪶️sqlite/📸️snapshot/🧮️semantic/🦀️.rs`
- `.../🧬️schema/💡️inferences/🧮️kernel-replay/🧠️evaluation/🦀️.rs`
- `.../✏️editor/🦀️.rs` (initialization declaration removed)
- `.../✏️editor/🕹️play/🦀️.rs` (initialization declared, doc line)
- `.../✏️editor/🧪️tests/🔬️unit/🧩️contributions-and-examples/🦀️.rs`

## cad and sourcing
- Static review: cad and sourcing already use the two-argument `mutation` closure (`|json, _|`); no source change needed.
- cad `check --workspace --tests` was attempted 7 times (logs `compile-integration-cad-{1..7}.log`). Outcomes: capacity-queue refusals for the 8 GB `semio_s_artifact_stdio_semio` unit, and repeated `No space left on device` in the shared rust image (`.cache/b/r/m`, last observed 31.9 MiB free of 8 GiB needed). No compile error attributable to code was observed; every `error` line is ENOSPC. Not verified.
- sourcing: not started; blocked by the same image exhaustion. Not verified.
- Re-run once the image has space: `repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --workspace --tests` from `📐️cad/🗿️artifacts/📐️cad` and `🪵️sourcing/🗿️artifacts/🗂️curation`.

## Update (cad retries after the image growth to 40 GiB)
- Driver script `$T/compile-integration-retry.sh NAME DIR` waits for 8 GiB free on `.cache/b/r/m` and retries `check --workspace --tests` up to 5 times on ENOSPC or capacity refusals. Status in `🗑️generated/compile-integration-cad.status`, logs `compile-integration-cad-a{1,2,3}.log`.
- Attempts: a1 refused for memory (rc 3), a2 ENOSPC (rc 101), a3 compiled with 0 code errors until the coordinator stopped the driver (SIGSTOP) and killed its cargo to free the image for the dev server and process3d gates. That attempt counts as infra, not as a result.
- cad: still not verified (no code error observed in any attempt). sourcing: not started. Resume with the driver script when the coordinator continues it (SIGCONT) or re-run it for cad, then sourcing (`🪵️sourcing/🗿️artifacts/🗂️curation`).
- Process3D status line above is unchanged and accurate: its last check (run 7) exited 0.
