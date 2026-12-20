# Replica Engine Refresh Cut

Blocker: `semio-framework-replica-engine` stood at 238303 of 262144 bytes (90.9 percent) of its source boundary; past it `repo-mcp:install` fails fleet-wide. The previous rounds exhausted the state-type cuts (`replica-engine-split.md`, `crate-boundary-headroom.md`); what was left were `impl Replica` blocks over a struct with about 100 fields. This round moves the refresh-loop steps into a crate above the engine.

## Result

| Crate | Before | After |
| --- | --- | --- |
| `semio-framework-replica-engine` | 238303 bytes (90.9 percent), 11 files, 2960 lines | 126922 bytes (48.4 percent), 10 files, about 1680 lines |
| `semio-framework-replica-engine-refresh` (new) | - | 120929 bytes (46.1 percent), 10 files, about 1530 lines |

Measure: `bash measure.sh <Cargo.toml>` (it takes the manifest path). The TypeScript limit reader failed once during the run (a concurrent edit broke an import of the cleanup command), so the final figures are the byte sums of the lib closure (`wc -c` over the files the measure lists); the first measure after the cut gave 127073 and 119508 bytes before small import prunes.

## Cut

Inherent impls cannot leave the crate of their type, so the moved steps became extension traits of `Replica` in the new crate. The method bodies moved verbatim; `self` is still `Replica`, so no call site inside a body changed. A step that the engine itself calls stays: the engine has no dependency up. The closed set (name-based call graph, every moved step has no caller left in the engine) is 45 methods, about 90 KB:

| Module (`🔁️replica/🔄️engine-refresh/…`) | Public trait (entry points) | Crate-private trait (steps) |
| --- | --- | --- |
| `📮️publish` | `Publish`: `publish_all`, `publish_paths`, `publish_new_paths` | `PublishSteps`: `publish_pass` (28 KB), `publish_reasserted`, `echo_verdict`, `ensure_home`, `expand_retired_packs`, `fleet_reads_sets`, `joining_marker`, `lift_resync`, `manifest_queued`, `mint`, `note_stale_write`, `published_by_others`, `rebaseline_joining`, `rebaseline_lift`, `unchanged` |
| `🛬️follow` | `Follow`: `follow_once`, `follow_within` | `FollowSteps`: `drain_releases`, `reapply_kept_rows`, `repair_register_gap` |
| `🔬️compare` | `Compare`: `compare_step` | `CompareSteps`: `compare_save`, `sweep_step` |
| `🧾️proof` | `Proof`: `proof_step` | `ProofSteps`: `explain_difference`, `judge_proof`, `prove_heads`, `refold_after_proof`, `refold_later`, `refold_step`, `save_table` |
| `🔭️drift` | `Drift`: `drift_step` | `DriftSteps`: `drift_ready`, `is_stale_copy` |
| `🩹️rejudge` | - | `RejudgeSteps`: `holders_of`, `rejudge_settle`, `rejudge_step`, `tend_blobs` |
| `🏛️reassert` | `Reassert`: `reassert_authority` (module and `Probe` moved out of the engine) | - |
| `👀️unpublished` | - | `UnpublishedSteps`: `watch_unpublished` |
| `🌿️stage` | `Hosted` (the git stage `Host` over a replica; it calls `publish_paths`, `ensure_home` and `mint`, so it had to move; `register_of`, `realm`, `object_path` went with it) | - |

Moved along with their only users: `STALE_WRITES_FILE`, `STALE_WRITES_LIMIT_BYTES`, `restore_executable`, `mark_sets`, the rejudge constants `TEND_MILLISECONDS`, `OFFER_PAUSE_MILLISECONDS`, `PAUSES_LIMIT`, `CANDIDATES_PER_PATH`.

Stayed because the engine needs them: `edited_after_rebaseline` and `edited_after_marker` (the `Follower` impl of `Replica` calls them, and `Follower` is a trait of another crate, so the impl cannot move), `compare_marker`, `rebaseline_caught_up`, `register_lag`, `refold`/`seed` entry points, the loose drain, the fold and the open.

## Surface

Not every field became `pub`. Only what a moved body touches was widened, each `#[doc(hidden)] pub`:

- `Replica` fields (21): `churn`, `home`, `bases`, `lineage`, `follow_cursor`, `lag_checked`, `lag_marked`, `head_compared`, `module_cursor`, `module_stamps`, `rings`, `pending`, `probes`, `damaged_seen`, `pack_checks`, `pack_budget_left`, `retire_checked`, `compare`, `refold_due`, `judged`, `proof`. The other `pub(crate)` fields are still crate-private.
- State types: `rejudge::Pass` (type and 5 fields), `rejudge::Strand` (7 fields), `unpublished::Watch` (2 fields).
- `Replica` methods (21): `at`, `publisher_held`, `read_retirement`, `register_lag`, `unappliable`, `own_retired`, `compare_marker`, `edited_after_rebaseline`, `edited_after_marker`, `compare_load`, `audit_held`, `fold`, `adopt`, `reload_ignore`, `rebaseline_caught_up`, `remember_hold`, `read_ledger`, `write_ledger`, `live_paths`, `compacted_origin`, `start_proof`.
- Free items: `never`, `hlc_origin`, `hlc_age_seconds` (`#[doc(hidden)] pub`).

The entry traits are the public API; the `…Steps` traits are `pub(crate)` and the new crate re-exports nothing from the engine. A trait for the step methods was needed instead of a wrapper struct: wrapper types would have needed `self.0.` on every body and would have broken the disjoint field borrows (`Deref` borrows the whole replica).

## Call sites (no re-exports, every use names the new crate)

- Engine scenario tests (`🧪️tests/🧪️.rs` and `🦀️.rs`, `⏱️throughput.rs`): the traits come in through the test root, `Hosted` through the crate path; the engine has the new crate as a dev-dependency (an integration test target links one engine copy, so no cycle of types; the lib unit tests do not use any moved step).
- Daemon (`🏃️daemon`): `🦀️.rs` (`Drift`, `Follow`, `Publish`, `Reassert`), `🧪️tests/🦀️.rs`, `🧪️tests/📮️.rs`, `🌿️git-glue/🦀️.rs` (`Hosted`).
- CLI verbs: `🔍️replica-verify-verbs` (`Hosted`), `🌱️replica-join-verbs` (`Follow`, `Publish`); `🔁️replica-verbs` needed nothing.

## Registration

`semio-framework-replica-engine-refresh`: folder-local `📦️packages/🦀️rust/Cargo.toml` (`[lib] path = "../../🦀️.rs"`, the dependency set of the engine plus the engine), member lines in the root `Cargo.toml` and `🧰️framework/Cargo.toml`, entry in `📋️build-owners.json`, path-only package entries in the root `Cargo.lock` (written by `cargo`, no registry or git entry changed). The `🧰️framework/Cargo.lock` holds none of the replica engine crates (siblings included), so it stayed. `refresh-split-locks.py` lists `refresh` as a child of the engine; `list` and `refresh` find no per-artifact lock that holds the engine without it (4 locks of `ui-contract-values-original`, another round, report `current`). `cargo metadata --locked --offline` passes for the root and the `🧰️framework` manifests.

## Verification

Env `RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check`, `--offline`, `timeout -s KILL 2400`, from each `📦️packages/🦀️rust`; script `replica-engine-refresh-cut-tests.sh <label> [crate dirs]`.

| Suite | Before | After |
| --- | --- | --- |
| engine lib | 1 passed | 1 passed |
| engine `scenarios` | 192 passed, 11 ignored | 192 passed, 11 ignored |
| engine `throughput` | 1 passed (floor 400 events/s) | failed three times on a loaded machine: 399, 368 and 220 events/s (load average 55 to 90 on the fleet host; the floor is a wall-clock rate and the baseline run, at about 400, sat on the margin). Same code path, static dispatch, no logic change; rerun when the host is idle |
| daemon lib | 58 passed | 58 passed |
| tiers lib | 37 passed | 37 passed |
| `…-engine-refresh` | (new) | 0 tests (builds; its steps are played by the engine scenarios and the daemon) |

The throughput test is the only open item: it asserts a wall-clock rate, so it needs an idle host to be a verdict.

`cargo check --tests` of the daemon and of the three CLI verb crates passes.
