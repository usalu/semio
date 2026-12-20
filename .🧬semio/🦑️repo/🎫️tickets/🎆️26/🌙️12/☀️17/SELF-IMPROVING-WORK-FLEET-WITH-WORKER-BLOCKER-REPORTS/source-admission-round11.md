# Source admission faults on workers, round 11

Paths: `SF` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready`, `FLUX` = `SF/🌬️source-in-flux`, `BR` = `SF/📣️blocker-report`, `DOOR` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall`.

## 1. g1-m13-259 "failed to load manifest for workspace member" (25x, 12-18 13:20 to 12-19 10:01)

Evidence (event detail of `g1-m13.jsonl`, `blocker.report:g1-m13-259`): `cargo fetch --locked --manifest-path ~/.l/3f08/c/e2904ebb35a6/.../cli/📦️packages/🦀️rust/Cargo.toml` failed with `failed to load manifest for workspace member <cut>/🧰️framework/.../📚️library/🏗️build/🧹️cache-gc/🔒️in-use/📦️packages/🦀️rust` (`No such file or directory`). The missing member is `cache-gc/in-use`, listed in the workspace `Cargo.toml` (line 916).

Not a capture omission: the member directory did not exist in the live tree at that time. Its `Cargo.toml` is born 12-20 13:29:15 here (m13: 16:11, m17: 13:30 by `fleet mesh call ... listing`), the sightings end 12-19 10:01. A peer had added the member to the workspace before creating the crate. The cut copies the tree faithfully; there is no member check in the capture, so a workspace that lists a crate the replica does not hold yet is cut as it is and fails at `cargo fetch` (m13/m17 ran the `native` stage, which has no recapture loop of its own).
Today: all 986 workspace members have a `Cargo.toml` (checked with a script over `Cargo.toml` `members`).

Coverage by round 10: no. The door loop only reads rustc `error[E....]` plus `-->`; the readiness classification judged only files below the checkout root, and the cut's `~/.l/<id>/c/<digest>/` path is outside it. The raw summary also hid the member (`<path>`).

Fix:
- `FLUX/🧬️schema/🔣️.json`: rule `workspace-member` (`failed to load manifest for workspace member ...`, file `<member>/Cargo.toml`, `replica`), policy `snapshotRoot` (cut root maps to the checkout), rule property `replica`.
- `FLUX/🟦️.ts`: `readyFluxFaultsV1` (all faults of the lines), `readySourceInFluxV1` judges a `replica` fault in flux when the file, its nearest existing directory or the replicated tree (`treeAgeMs`) changed within `recentMilliseconds`. The supervisor passes `treeAgeMs` (`ready/🟦️.ts`, one call site).
- `BR` summary rule: the cut root is stripped, so the blocker names the member (`...workspace member \`🧰️framework/.../🦀️rust\``), one blocker per member.
- Door: `DOOR/✈️flight/🦀️.rs` `replica_fault`/`checkout_path`: the install loop recognizes the same lines, maps the cut path and treats a moved tree or a changed directory as source in flux (recapture).
Residual: a tree that really lacks the crate for a day (as here) is only in flux while the tree moves; afterwards it is a named failure and, as a flux, escalates to blocking after 30 min.

## 2. g1-m13-550 "module fresh_direct has no single matching file" (25x, m04 21x, m13 4x, until 14:30)

Evidence: `HEAD` has `mod fresh_direct;` in `script-runtime/🦀️.rs` with the file next to it; a peer moved the module into the build-graph crate (`🕸️graph/🦀️rust/fresh_direct.rs`, created 12:36) and rewrote the `mod` line (script-runtime `🦀️.rs` 13:33:33). m13 hit the window between the two edits (08:40-09:21). Current tree: no `mod fresh_direct` in script-runtime, `pub mod fresh_direct;` in the graph crate which holds the file.
m04: `fleet mesh call g1-m04 read` of the file returns 49962 bytes with mtime 13:33:33, equal to this tree, and no `fresh_direct.rs` in the directory, so m04's tree is consistent. Its sightings 13:36-14:30 came from an install that cut or held an older tree (sync-off; the install log names the old `mod`). m04 now fails the native stage on a different, equally stale-tree fault (`Export named 'createPressureCheckpointsV2' not found ... host-capacity/🛡️warden/📸️pressure-checkpoint`, ready-log-native-failed 14:45) and attempts 2767 mostly for memory; operator step: re-enable replica sync on m04 (or rebaseline) when its owner decides.
Similar single-file faults (g1-m10-559 `owned-growth` module `delivery`, g1-m10-564 `unix_snapshot`, g1-m11-315 and g1-m16-419 `footprint_sample`) are the same class: a module declared before its file or the reverse during a peer move. Round 10 does not cover them (no rustc error, only the admission refusal `source.unresolved-module`, which the readiness loop counted as `source-transient`, reported as a blocking failure).
Fix: rules `rust-module` (EN, DE and key forms) in the policy; a module fault is source in flux when the declaring file, its directory or the tree moved within the window; the door recognizes it as well. Otherwise it stays a named failure (`Rust source <file>: module <m> has no single matching file`).

## 3. g1-m03-40 and g1-m03-43 "The native compile fallback failed: repo:install failed (101)"

Evidence: `nativeFallbackReasonV1` (`💻️client/🔌️mcp/🔨️build/📦️release/🛟️native-fallback/🟦️.ts`) throws `The native compile fallback failed: repo:install failed (101): <first rustc error>\n<tail> / <German>`; the log also holds `First failure (rustc) in semio-framework-repo-cli: error[E0616]: field \`name\` of struct \`journal::Record\` is private`. Two defects in the cause selection (`BR`):
1. The pattern for `First failure (...)` did not accept the ` in <crate>` form, so the one line that names the first error never matched; the selection fell to an `error: could not compile ... due to 14 previous errors` umbrella line (or, for the oldest reports, the generic fallback line). Different compile errors of different crates and runs shared one fingerprint.
2. An umbrella line is a cause pattern but names no error.
Fix (schema first, `BR/🧬️schema/🔣️.json`): `First failure(?: \(...\))?(?: in \S+)?: ` in `causePatterns` and the summary rule; new `umbrellaPatterns` (`error: could not compile`, `error: aborting due to`): an umbrella cause gives way to the nearest specific cause line before it, else stays. TS and the Python oracle implement it. Vectors (real lines of g1-m03-40, g1-m03-43, g1-m13-259): the blocker is now `error[E0616]: field \`name\` of struct \`journal::Record\` is private`, and another first error would be another blocker.
Last sightings 12-20 04:29 (m14): the tree compiled the CLI crate since (the private-field errors are gone), no code fix is needed for the fault itself, only for its report.

## 4. g1-m21-150 "Frozen release Cargo preflight failed: refused process.source.generated-needs-compiler" (12-20 15:53)

The refused file is `host-capacity/🧬️schema/🦀️.rs`, which reads `include_str!(concat!(env!("OUT_DIR"), "/Policy.json"))` under `cfg(feature = "validation")`; its crate has `build = "../../🏗️compile/build.rs"`. The admission accepts such a read only when the unit has its own `build-script-run` dependency and a deferral map is passed (`ownsGenerator`); the retained preflight passes the map.
Probe (scratch script, real `readRustSourceClosureV1` on the current tree with a compiler-generated owner): with `feature=validation` the closure is admitted and defers `Policy.json Request.json Plan.json Host.json EstimateStore.json`; without the feature nothing is read. So the preflight refuses nothing it should generate on the current tree. The crate's `Cargo.toml` (08:12), `build.rs` (11:05) and `🦀️.rs` (13:02) predate the failure by hours: m21 is one of the workers being rebaselined by the install session (m21-60), so its cut held the file without the build-script edge, a half-applied replica.
Fix: rule `generated-input` (EN, DE and key form): while the replica applies it is source in flux, otherwise a named failure with the file. Door: the same recognition.
Not verified: the m21 tree itself (not read); the claim "half-applied replica" is an inference from the dates and the probe.

## Does round 10 cover the four?

No. Round 10 recaptures only on rustc errors; none of the four are rustc errors (item 3 is one, but it was a report-quality fault). The recapture and retry lives in the door (`DOOR`); the readiness loop gets the same classification from the same policy file.

## Verification

- `bun test FLUX/🧪️tests/🟦️.test.ts`: 6 pass (new vectors `faults` 8 rows, 8 new `classify` rows, Python oracle `🐍️.py`, plus a test on a real log).
- `bun test BR/🧪️tests/🟦️.test.ts`: 15 pass (5 new `causes` rows from real events).
- Door: `cg.sh test -j 2 -p semio-framework-repo-cli-build-request -- flux fault compile_errors`; new tests `faults_of_a_half_applied_replica_are_named_like_the_readiness_loop_names_them` (reads the shared vectors) and `a_module_without_its_file_...`. See the final result at the end of this file.

## Files

Changed: `FLUX/🧬️schema/🔣️.json`, `FLUX/🟦️.ts`, `FLUX/🐍️.py`, `FLUX/🧪️vectors.json`, `FLUX/🧪️tests/🟦️.test.ts`, `BR/🧬️schema/🔣️.json`, `BR/🟦️.ts`, `BR/🐍️.py`, `BR/🧪️vectors.json`, `SF/🟦️.ts` (one argument), `DOOR/✈️flight/🦀️.rs`, `DOOR/✈️flight/🧪️tests/🦀️.rs`. Created: this report. Removed: none.

Install needed for the new classification to run on workers (the supervisor, the door and the blocker reporter ship with the next install).

## Result of the cargo check (17:15, `cg.sh check -j 2 -p semio-framework-repo-cli`)

The repo CLI crate does NOT compile from the current tree, for reasons outside my files (live half-landed peer edits):
- `semio-framework-repo-cli-replica-verbs` (lib): `unresolved import semio_framework_process_identity`, `cannot find crate libc`, `cannot find crate semio_framework_replica_entry` (its `Cargo.toml` lacks the dependencies its source uses).
- `DOOR/🦀️.rs` (staged edit, mtime 15:23) declares `#[path = "📜️diagnostics/🦀️.rs"] mod diagnostics;`, and that file does not exist (earlier error: `couldn't find file`). It also blocks `cg.sh test -p semio-framework-repo-cli-build-request`, so the two new door tests (`DOOR/✈️flight/🧪️tests/🦀️.rs`) are written but NOT run; the door code is unverified by a compiler.
- Earlier today (16:50) `semio-framework-value` failed on `shared_typed_root_projection` (a peer re-export of a macro not yet defined); that one healed by itself.
These are exactly the faults of this round (a module without its file, a crate without its dependencies); the owners of the install and replica-verbs edits must finish them.

## Door repair (coordinator task, 17:50)

History (`hist.py`): the door `🔁️reinstall/🦀️.rs` was c5c384e3 (g1-server 10:33:49); g1-m03 blind-put 2dac9b37 (15:21:08) and 17e862c3 (15:21:40, equals the file on disk). m03 also put flight `cf40db50` (15:21:07, base 0f95eacb: only one added `if cancelled() { return Outcome::Cancelled; }`), flight tests `94e9a770` (only an added live-cancel test) and schema `46181a27` (14:11, only the keys `logFile reinstall-run.log`, `previousLogFile`, `maximumLogBytes`). Those three are compatible with round 10 and were kept (the flight files carry my later edits on top: g1-server 16:46 73cc0350 and c74bd6ec).

Merge (door, one pass by hand, base c5c384e3 plus m03's feature):
- Kept from m03: `mod diagnostics` (path `📜️diagnostics/🦀️.rs`, published by the coordinator), `SharedLog`, `write_log`, `install_note`, the log opened only for the background flight (`handoffs == maximumHandoffs` and install source heal) with the terminal line and `sync`, `Detached` without a raw log file, silent stdio of `background_command`, the cancellable `run_teeing` over `process_owned_child::{run_observed, tool_streams, Observed, Stop}`, `Outcome::Cancelled` after a cancelled run, `transient_pause` with `!cancelled &&`, the `Refused` exit-75 test, the tee test.
- Restored from round 10: `semio_framework_repo_installation`, `semio_framework_repo_cli_launcher_context` (replacing the `crate::repo_cli::...` paths, tests included), the texts ANCESTOR, GONE, STUCK, RECAPTURE, CHANGED and INSTALL_STAGE, `pub` visibility, the quiet gate from the in-flux policy (`settle*Milliseconds`), and the whole recapture block (`flux_cause`, `recaptureMaximum` / `recaptureRecentMaximum`, the `flux` progress line, now through `install_note`).
- `📦️packages/🦀️rust/Cargo.toml`: added `semio-framework-process-owned-child` (`🏃️process/🪓️termination`) and `semio-framework-filesystem-workspace` (for diagnostics); `Cargo.lock` updates itself on the first build.

Not verified: the build. `cg.sh test -j 2 -p semio-framework-repo-cli-build-request` stops before the door crate: `semio-framework-value` fails with `unresolved import semio_framework_value_snapshot_projection::shared_typed_root_projection` (17:36 a peer edit of `🌱️value/📽️projection/🦀️.rs` and `🔗️shared-root/🦀️.rs` that both define the macro; earlier `E0428` defined multiple times, now `E0432`). That belongs to the parent session's agent. So neither the door tests, my two new door tests, nor `cg.sh check -j 2 -p semio-framework-repo-cli` ran after the merge. Rerun both once that crate compiles.
