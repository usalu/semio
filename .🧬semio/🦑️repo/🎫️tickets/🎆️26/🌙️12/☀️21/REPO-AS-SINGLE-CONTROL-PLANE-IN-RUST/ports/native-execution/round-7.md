# 🧷️ The joint round after turn 7

One copy, one link for 0c, 7-owners, 8, turn 14's Rust and `outcome-packages/P0-test-repairs.patch`. Nothing starts before the coordinator's word.

## Order

1. `sh round-7.sh refresh`: brings the copy to the live state. Turn 14's Rust is already live and comes with it; so does turn 7 once it is live.
2. `sh round-7.sh apply`: 0c, 7-owners, 8, P0-test-repairs. Each is tried dry first; the script stops at the first that does not fit.
3. `cargo update --workspace --offline` in the copy: no patch adds a dependency, so the lock must stay equal.
4. `sh round-7.sh check` (all crates below), then the test groups. `check.sh` does not start below 13.5 GiB free and stops when it is reached.

`sh round-7.sh turn7` rehearses turn 7 in the copy as long as it is not live.

## Rehearsed on 23 Dec against the live state after turn 6

- Turn 7 (`apply`, `-local`, `-reads`, `-claims`, `-reading`, `-tasks`), then 0c, 7-owners, 8, P0: all apply.
- Turn 7 does not touch `current_plan.rs`; turn 6 left it as patch 5 had it.
- No caller of the removed `declared_registry` is left.
- `turn10.patch` no longer fits after turn 7 in four files: `⚙️operations/🔣️catalog.json`, its two runtime copies (`📖️help/🗜️runtime`, `🗜️runtime`) and `🏷️claims/⌨️command/🦀️.rs`. None is touched by the patches of this round. `turn10-with-slice8.patch` fits.

## Crates

| Part | Compile and test |
| --- | --- |
| 0c, 7, 8 | `repo-cli`, `repo-graph-registry`, `repo-graph-generation-reader`, `repo-command-build`, `repo-mcp` |
| P0 | `repo-runtime-adoption`, `repo-cargo-generated-sources`, `repo-cargo-request` |
| Turn 14 | the confirmed list at the end of this file: 8 to compile and test, 2 to compile only |

Not in this round: `repo-commands` (`⌨️cli/📇️commands`). No workspace manifest names it in the live tree; it becomes a member through the dependencies that `one-catalogue/turn10.patch` adds. P0's repair of its test is applied here, but is compiled and tested only with turn 10.

The lists are in `round-7.sh`: `sh round-7.sh check`, then `own`, `p0`, `turn14` and `cli`: one crate at a time, its test programs deleted after the run, `repo-cli` last.

After the tests: `measures_the_declared_plan_of_a_real_crate_target` with `--ignored --nocapture` under `/usr/bin/time -l`, for the 300 ms and 300 MB goals.

## Turn 14: confirmed crate list (ab80760a, 23 Dec)

Method: every `.rs` file traced from the target roots of all 5491 manifests through `mod`, `#[path]` and `include!` (not by the nearest `Cargo.toml`), and every patch tried with `patch -p1 --dry-run`, forward and reverse. No build.

**Four patches are not in the live tree**, so their crates have no change in this round: `native-removal-door`, `windows-short-root`, `adopted-booking`, `warden-says-refused`. If one of them goes in before the round, its crates come back.

| Compile and test | Why |
| --- | --- |
| `semio-framework-process-identity` | `decisions` |
| `semio-framework-repo-cache-gc-decision` | `decisions`, `machine-json`, `superseded-rust` |
| `semio-framework-repo-cache-gc-reader` | the same, `places`, new capture id length |
| `semio-framework-repo-cache-status` | `decisions`, `machine-json`, `machine-protected` |
| `semio-framework-repo-fleet-status-reader-workers` | `decisions` |
| `semio-framework-checkout-snapshot-lease` | short capture names (retained tests, id length) |
| `semio-framework-repo-cli-cache-status-command` | **was missing**: pressure run and status command (`repo-cli` compiles the same files and is in the 0c row) |
| `semio-plugin-describe-emitter` | reads the capture id length from the changed schema; its freshness test only |

| Compile only | Why |
| --- | --- |
| `semio-framework-replica-daemon`, `semio-framework-replica-engine-persist` | retention patch 4 |

**Drop from the turn 14 row (no changed file):** `capacity-decision`, `repo-capacity-command`, `repo-disk-admission`, `repo-installation`, `repo-cache-custody`, `repo-cargo-seeded-lane`, `repo-cargo-image-shards`, `repo-cargo-unit-hashes`, `repo-cargo-lanes`, `repo-cargo-broker`, `repo-doctor`, `repo-workspace-cleanup`, `repo-fleet-status-readers`, `compaction`, `process-machine-state`, `agent-sessions`, `replica-native`, `replica-supervisor`.

**Files without an obvious crate.** Compiled by no crate: `ports/cache-gc/compare/scan.rs` (ticket probe), `🧹️cache-gc/🚪️removal-door/{🦀️.rs,🧪️tests/🦀️.rs}` and `📸️checkout-snapshot/🏠️short-base/🧭️route/🦀️.rs` (not in the tree: unapplied patches), `📸️checkout-snapshot/🏠️short-base/🧪️tests/🦀️.rs` (in the tree, but no `mod` names it; `windows-short-root` is meant to). `📸️checkout-snapshot/🏠️short-base/🦀️.rs` is compiled by `checkout-snapshot-lease`, `repo-cache-gc-reader`, `repo-cache-status` and `repo-stage-lock` (unchanged in this round).
