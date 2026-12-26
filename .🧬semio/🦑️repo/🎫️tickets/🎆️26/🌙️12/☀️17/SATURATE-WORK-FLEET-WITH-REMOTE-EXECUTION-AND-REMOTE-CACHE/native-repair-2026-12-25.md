# 🔧️ Native repo CLI repair, 2026-12-25 (hub g1-server)

Nothing landed. Three changesets are prepared and **not compiled, not tested, not land-checked** (no Rust on the hub while the `rust` partition is unpublished). Coordinator's decisions:

| stage | state |
|---|---|
| `native-capacity-stage` | **waits for the user**: the code was taken out on purpose, its notes ask for the owner's agreement, `revise_waiter` has no caller. `capacity-ledger` and `capacity-sampling` tests stay red |
| `native-lanes-stage` | **stays out**: rule = non-test caller and not removed on purpose. No removal found, but no non-test caller ever existed. `repo-cargo-lanes` tests stay red |
| `native-tests-stage` | candidate, needs a compile proof |

## Reported failures against the live tree

| item | live tree |
|---|---|
| `semio-framework-repo-cache-custody` (lib) does not compile | the local release check reached crates that depend on it and printed no error before it was ended |
| unresolved modules `active` (run-record), `peaks` (cargo-grant) | both files exist |
| E0432 `super::readiness::unanswered` | no such import found by search in `🧰️framework` |
| frozen native operation catalogue differs | equal now: `catalogueRuntimeTextV1()` == `🗜️runtime/🔣️.json` (244738 characters each) |
| test targets | still broken, see the stages |

## Compile runs

| command | result |
|---|---|
| `repo cargo --store=shared --configuration=release [--parallelism=4] -- check --manifest-path <cli Cargo.toml>` | no result: ended at exit 130 (restart for parallelism, then the coordinator), about 400 crates, no `error` |
| `repo fleet run --on any --seconds=2400 cargo check --configuration=release --bins <cli package dir>` (g1-m11, run `20261225T204239750Z-18838-qe2nd7`) | **exit 0**, `Finished release profile`, no `error` (wrapper run `20261225T204113492Z-63109-krzep4`, 1862.7 s): the repo CLI library and bins compile on the live tree as of about 21:42 |

The worker check covered every bin of the root workspace, not the test targets, and not the frozen preflight's source-closure and catalogue steps. It does not include any of the three stages.

## Preflight steps outside the worker check (by reading, no cargo)

- **Source closure:** `readRustSourceClosureV1` (the preflight's resolver) on the live tree resolves both roots without error. run-record: `🦀️.rs`, `🎚️capture`, `🪦️warden-note`, schema JSON. cargo-grant: `🦀️.rs`, `📈️peaks/🦀️.rs`, `🧬️schema`. `active` is mounted by no module of run-record: `active.rs` (tracked, with `launch.rs`, `owner.rs`, `receipt.rs`, `failure_scan.rs`) is outside the closure. Only these two roots were resolved, not the closure of the whole release.
- **Operation catalogue:** the live authored catalogue compacts to the live `🗜️runtime/🔣️.json` byte for byte. Its test `⚙️operations/🧪️tests/🗜️runtime/🟦️.ts` passed on g1-m11 (3 pass, 0 fail, run `20261225T211355901Z-94641-nb63wo`); the test uses vectors, the live pair was compared by script. A frozen cut was not made.

## Stages (`~/.local/share/semio/`)

All bases equalled the live files after the move; `stage.json` holds no absolute path. `repo land` was not run on them.

| stage | files | content |
|---|---|---|
| `native-lanes-stage` | cargo lanes `🦀️.rs`, cargo session `🦀️.rs` | `host_disk_for_placement` and its use by the session |
| `native-tests-stage` | growth pending tests, dashboard open-ready test, graph producer test, fleet-status `🚀️offload/🦀️.rs`, scheduler `⌨️command/🦀️.rs`, new `native-backends.json` | see below |
| `native-capacity-stage` (**frozen folder** `🧰️framework/🔨️modules`) | host-capacity `📡️sampling` (lib, darwin, linux, controllers), `🎫️gate/📋️rows` | `paged_swap_bytes`, `SwapBaseline::rate`, `swap_baseline`, `revise_waiter` |

`native-capacity-stage` and `head-release-stage` (`📏️decision`, `🪂️horizon`, backfill tests) have no file in common.

## Where each restored function comes from

| function | origin |
|---|---|
| `host_disk_for_placement` | **rewritten** from its unit test (`🏊️pool`). No definition found in git history, `.cache/f/lost`, or the staged trees under `~/.local/share/semio` |
| `paged_swap_bytes`, `SwapBaseline::rate`, `swap_baseline` | **original**, g1-m03's version from `~/.local/share/semio/fleet-native-2026-12-22/stage` (journal blob `8f1ab5d2`, also `land-ours-rollback/3f08bbea4d32/20261222-073301`) |
| `revise_waiter` | **original**, same stage (blob `3d495817`) |

- That g1-m03 wave was reverted **on purpose** on 2026-12-22 (live failed on `run_record::first_failure`, see `native-green-2026-12-22.md`); its notes ask that the owner agrees before it lands.
- The original Linux sampler also rewrites cgroup controller resolution (`🎛️controllers`). The Linux code is `cfg`-gated: a check on macOS does not compile it.
- One change to the original: `into_record` stays beside `swap_baseline`, because `🏗️build/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs:538` calls it.

## `host_disk_for_placement`: history

- `git log -S` over the cargo lanes and cargo session folders finds only test commits: `95907161be5` (12-17 04:24, the pool test's observer calls `lanes::host_disk_for_placement`) and `a4148354808` (12-17 21:11, the observer drops the call, a unit test of `super::host_disk_for_placement` appears). No definition and no non-test caller was ever committed, and I found no note or rollback record of a removal.
- The session caller in `native-lanes-stage` is new (mine).

## `native-tests-stage`: which side was outdated

| change | outdated side |
|---|---|
| `released.parse::<usize>()` (growth pending test) | test (does not infer) |
| `ReadyRequest.incarnation` (dashboard test) | test: the code added the field |
| `seal::build(…, &|| false)` (graph producer test) | test: the code added cancellation |
| `read_offload(…, cancelled) -> Option<Json>` | code: the test (since `f7277870b18`, 12-22) expects cancellation the library never had; production `read()` calls it. Rewritten |
| `seam::tick::expire` export (scheduler) | code: the test imports it since `95907161be5` (12-17), the seam never exported it; only the test uses the export |
| `native-backends.json` | test input never committed; newly written |

## Errors reported by workers, read against the live source (no compile)

`repo blocker list --json` gives first and last report; worker records carry no time for their stored fault, so a late "last report" can be a repeat of an old fault.

| error | first / last report | in live source |
|---|---|---|
| cache-custody lib (`g1-m14-442`) | 12-22 10:12 / 12-25 21:40 | no: compiled in the worker check |
| `readiness::unanswered` (`g1-m18-674`) | 12-22 21:00 / 12-25 21:52 | no: `pub fn unanswered` is in `🚦️ready/📐️observation/🦀️.rs:258` (in git since 12-22 16:01), the lib of `semio-framework-repo-fleet-readiness` |
| unresolved `active` (g1-m02 record) | blocker of this class `g1-m14-393` 12-22 only | no: the live run-record `🦀️.rs` declares no `mod active`; a worker that reports it holds another version of that file than the hub (`active.rs` is left over from the reverted wave) |
| unresolved `peaks` (g1-m22 record) | same class | no: `📈️peaks/🦀️.rs` exists and is tracked (mtime 12-23 03:56) |
| operation catalogue differs (`g1-m16-470`, g1-m08 record) | 12-21 14:35 / 12-21 20:03 (blocker) | no: authored and runtime catalogue agree |

All five were first reported before 12-23. None shows in the live source, and the worker check above passed.

## Other fixes in `native-tests-stage`

- `read_offload` takes `cancelled` and returns `Option<Json>` (rewritten: its test passes a sixth argument).
- Scheduler seam exports `tick::expire` (test `🧿️companion` imports it).
- Test updates: `parse::<usize>()`, `ReadyRequest.incarnation`, the third argument of `seal::build`.
- `native-backends.json` (workspace-cleanup test input, never committed): **newly written** with the two backing names of `is_native_image_path`.

## Open

- `repo-mcp-front`: the manifest declares the `semio-mcp-front-fake-backend` bin and the test uses the standard `CARGO_BIN_EXE_` variable. No change. Presumably the health sweep compiles the test without the bin; not verified.
- `repo-runtime-adoption`: the `📥️adoption/🎒️fleet-archive` test expects `acquire(&Installation, …)` without archive name and size; the library takes `version::RuntimeStores` and reads both from it. The new design is in no source I saw. Needs its author.
- `repo-test-runner`: the test uses `listing::Evidence`; no `listing` module exists in `🦀️test-rust`. Needs its author.
- `revise_waiter` has no caller in the Rust gate (`🚪️selection` keeps `unreachable_since` in memory).
- The health sweep shows only the first error of a crate, so each staged test crate can have more.
- No ticket was opened or closed by this agent (work filed in the existing fleet ticket).

## Coordinator decision, 25 December 22:20

- `native-backends.json` is taken out of `native-tests-stage` (kept in `~/.local/share/semio/set-aside-2026-12-25/`): it was written from the names `is_native_image_path` recognises, which is the code under test. `semio-framework-repo-workspace-cleanup` tests stay red until the original input or an independent source is found.
- The `seam::tick::expire` export stays: the function exists, only its visibility changes.
- `native-capacity-stage` and `native-lanes-stage` wait for the user.
