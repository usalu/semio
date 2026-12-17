# Raster Rust Baseline 2026-12-14

Status: INCOMPLETE. Native raster tests blocked by ENOSPC on the 31 GiB Rust image (`.cache/b/r/m`); framework crate and wasm32-wasip2 not yet run.

## Commands and results
| # | Command | Result |
|---|---------|--------|
| 1-3 | `repo run @semio-tech/raster-raster-rs:check` | Failed `BUILD_OWNER_MANIFEST_ABSENT` (stale iso16757 `catalogue-model`, then en1993 `general-cases` manifests); third try hung ~2.5 h in the graph queue |
| 4 | `repo cargo ... test -p semio-s-artifact-raster-raster -p semio-framework-raster` | Package not found: raster is a nested workspace; use `--manifest-path` |
| 5 | `repo cargo ... test --manifest-path <raster rust Cargo.toml>` | ENOSPC (disk image full) |
| 6 | same | Compiled; lib tests 6 passed; `authoring_law` failed to compile (5 errors, API drift) |
| 7 | same, after test port | Compiled; `authoring_law` panicked: "shared semantic source requires its original caller authority" |
| 8-12 | same after helper fix, `--parallelism=4` then `2` | ENOSPC in unrelated stdio crates (`stdio-svg-snapshot`, `stdio-semio-model-member`, `stdio-semio-video`, `3d-brep-tessellation`, ...) |

## Failures, root causes, fixes
1. Stale registry row: removed `semio-s-artifact-norm-iso16757-model-catalogue` from `📋️build-owners.json`. The en1993 `general-cases` row is in the graph service cache, not the file; unresolved.
2. `authoring_law` test used the old `author_through_document_store` signature (now takes an observe callback and returns only rows). Ported `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/⚖️authoring-law/🦀️.rs` to the callback API (pattern from the shooting plugin test).
3. Helper funded the catalog with only capacity and depth (copy bytes 0), so Raster's shared-semantic catalog (non-zero copy demand) was refused. Fixed `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚖️authoring-law/🦀️.rs` (`author_through_document_store`): grant now built from the app's full quoted demand and admitted via `complete_unscheduled_catalog`. Config helper unchanged.

## Remaining
- Fix 3 is unverified: no run has got past compilation of deps since.
- Rerun native tests once the Rust image has headroom (concurrent lanes each grow ~11 GiB; disk-admission fix not yet live): `repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --manifest-path <raster rust Cargo.toml>`.
- Run `semio-framework-raster` (root workspace, `-p`).
- Build both for wasm32-wasip2.
- Graph targets (`repo run ...:check/test`) blocked by the stale en1993 owner row.
- Logs in `🗑️generated/` (raster-native-test-*.log) to be deleted when done.

## Update after native binary rebuild
- New repo binary live (see native-repo-binary-rebuild-2026-12-14.md). Run with `--parallelism=2` still hit ENOSPC on the 31 GiB Rust image (other lanes filled it to 100%), then was stopped by the coordinator on purpose so the dev server launch gets the image.
- `repo cache gc --area=rust` afterwards: 15 GiB free.
- PAUSED: raster native test, `semio-framework-raster` and wasm32-wasip2 builds resume only when the coordinator says so. Fix 3 (authoring-law helper) remains unconfirmed.

## Run 14 (workspace, parallelism 2), paused by coordinator
- `repo cargo ... test --workspace --no-fail-fast --parallelism=2 --manifest-path <raster rust Cargo.toml>`; log `🗑️generated/raster-native-test-14.log`.
- Stopped with SIGINT (exit 130) at the coordinator's request so the dev server relaunch has the host's memory. It was still in the dependency compile phase (about 299 crates compiled, last `zerofrom-derive`/`digest`): no raster crate had compiled, no test ran, no error occurred.
- Earlier workspace runs 11-13: ENOSPC on the Rust image plus a memory refusal of the top crate (run 11), then two interruptions by the coordinator (12, 13).
- No raster test result exists yet. PAUSED until the coordinator resumes: workspace tests incl. editor-clipboard / -store-preparation / -action-bridge, then `semio-framework-raster`, then wasm32-wasip2.

## Runs 17-22 (2026-12-15)
- Lane path of run 20: `.cache/b/r/m/u/l/p387d3` (fixed Rust image, warm lane, image 37 GiB).
- Run 17/20/21 (workspace, parallelism 2): every dependency and workspace crate incl. editor-clipboard, -store-preparation, -action-bridge compiled; the top crate `semio-s-artifact-raster-raster` (lib) was refused by the compiler broker (needs ~7834 MiB, grant 2.4-3.9 GiB; 7.4 GB held by other reservations). NOT RUN (capacity), not a code error. No tests ran, because cargo builds all test units before running any. `--exclude semio-s-artifact-raster-raster` does not help: other workspace members depend on the lib.
- Top crate and `authoring_law` now owned by another agent (compiling the test build within ~4 GB); fix 3 (authoring-law helper) is verified only by their run.
- Run 18/19 (cold lane) and run 22 (`-p ...-editor-panels tree_root_header`, lane `pd62b6`, cold): ENOSPC while the warm lane p387d3 (14 GB) was held by another job; a cold lane rebuilds all dependencies and the image (37 GiB) fills.
- Pending: i18n tests `tree_root_header` (-editor-panels) and `created_layer_names` (-editor), other crates' tests by `-p`, `semio-framework-raster`, wasm32-wasip2. Each needs a lane with room; run one cargo job on the image at a time.
