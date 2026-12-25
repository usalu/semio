# 🛬️ Lane landings, 24 December (from 16:20)

## Live (rollback ids, `repo land rollback <id>`)

Batch 2, applied 20:20, all gates passed (type check 351 s, suite law 1306 s, tests 2303 s, run on the hub only). Checked after: staged files are the live bytes, cache `/healthz` answers ok, `repo` runs.

| stage | rollback id |
|---|---|
| `registry-keeps-keys` | `registry-keeps-keys-stage-20261224T192016-a413c1` |
| `narrow-recheck` | `narrow-recheck-stage-20261224T192017-f7e6e4` |
| `resident-charge` | `resident-charge-stage-20261224T192017-8a1312` |
| `mcp-level` | `mcp-level-stage-20261224T192017-df2119` |
| `growth-kill-records` | `growth-kill-records-stage-20261224T192017-9005f3` |
| `growth-sidecar-path` | `growth-sidecar-path-stage-20261224T192017-b97fd5` |
| `disk-stage/births-census` | `births-census-20261224T192017-32381a` |

Batch 3, applied 25 December 00:26, gates passed (type check 506 s, suite law 989 s, tests 1302 s). Hub checked: staged files live (two `batch-blame` files merged with `narrow-recheck`), cache `/healthz` ok. Reverts are watched at 15, 30 and 60 minutes.

| stage | rollback id |
|---|---|
| `over-grant-stop` | `over-grant-stop-stage-20261224T232626-348426` |
| `cargo-check-floor` | `cargo-check-floor-stage-20261224T232626-99ac01` |
| `hold-per-server` | `hold-per-server-stage-20261224T232626-6e619e` |
| `batch-blame` | `batch-blame-stage-20261224T232626-a7f6d1` |

### Fleet arrival

The hub published nothing to the workers from 10:03 to 20:56 (its sync service only received after the reboot; restarted by the coordinator). g1-m07 held the old bytes of all five sampled batch 2 files at 21:06, and had 4 of 5 at 21:22. Still old there: `🛰️fleet/🪪️identity/🟦️.ts` (the `registry-keeps-keys` file), sha256 `aeac197d…` against `b4ad4505…` on the hub; reported to the coordinator.

Batch 3 arrival: g1-m07 34/34 same as the hub (01:07), g1-m17 34/34 (01:08). Reverts on the hub: 0 of 90 files changed at +15, +30 and +60 min.

## Running (state at 25 December 03:56)

`T` is this ticket folder; logs are in `T/🗑️generated/landings/`. Each landing is a `sh T/cache-hits-land-beside.sh` wrapper around `repo land`; `land exit N` in the wrapper output and `Landed …` or `Refused …` in the log end it.

Batch 5 is done (04:42, both landed, nothing left out): `stage-stale-base-rust-20261225T034239-bfeb40`, `stage-resume-gap-20261225T034240-990aab`. The three replica tests are red on live too (same names, the gate says "not caused by this stage"); the Rust twin `⚙️engine/🧪️tests/🦀️.rs` is red on live without a named test. Hub 13 of 13 files live, g1-m07 13 of 13 at 04:43. Those three data-safety tests stay broken on live and need an owner.

| landing | wrapper pid | log | parts |
|---|---|---|---|
| TypeScript batch 4 | 15407 | `batch4.log` | `image-holder`, `stage-stale-base-ts`, `admission-floor`, `stage-receive-only`, `bundle-b`, `any-absent`, `landing-speed`, `health-rest`, `agent-mesh-receiver`, `stale-ready`, `head-release`, `cache-digest-churn`, `stage-silent`, `recycled-queues` |

At 03:56 batch 4 has a red `tests` gate (the batch then leaves red stages out and judges the rest). Batch 5 has three failing replica tests in its `tests` gate (merge of inbound edits twice, receive-only join).

What to do with each outcome:

- `Landed …`: note the rollback ids, compare the landed files on the hub with the stage trees, sample one worker (`repo fleet mesh call g1-m07 read`, compare sha256).
- `Refused …; nothing was applied`: live is unchanged. Record the gate and the failing test; do not rerun.
- Some stages left out: record each with its reason; they return to the queue below.
- Halfway (no `repo land` process left and the log has neither `Landed` nor `Refused`): run `repo land status --language=en`. If it shows a rollback point for this landing, or `Verifying the applied files` is in the log without `Landed`, run `repo land rollback <id>`, then compare the hub files with the stage `base/` hashes. Without a rollback point nothing was applied. A landing hanging for minutes at 0 % CPU in a gate phase can be killed; nothing is applied before the gates pass.

`stage-compute-3` (Rust) is done: live on the hub since 03:13, rollback `stage-compute-3-20261225T021331-97f256`; its one failing crate fails the same on live. `retirement-device` is done: live since 02:54, rollback `retirement-device-stage-20261225T015435-507ea9`, on g1-m21 4 of 4 files at 03:14.

## Queue (not started; weekly usage limit, no further batch)

In this order, TypeScript and Rust never together:

1. Stages that batch 4 or 5 leave out, once fixed.
2. Rust: `stage-capacity-clean` (bases current at 03:31), with `stale-ready-native` only after `stale-ready` is live.
3. Rust: native's delete-breaker fix (not handed over yet), on top of `stage-stale-base-rust` and `stage-resume-gap`.
4. Rust: `rebaseline-lift`, merged by hand onto `stage-stale-base-rust` near engine line 200; recovery owns it.
5. Rust: the older queue (contract-facts, pack-check-resume, why-not-ready-held + held-diagnosis, receive-only, health-rust, land-status, remote-access, replica-memory, native-holder-measure, change-groups-engine), at most 3 parts per landing.
6. TypeScript: `mcp-idle-release` after a real run reports SUCCESS; `admission-width` and `rebaseline-fix` after a rebase on the landed `policy.json`.

## Refused

- 01:42 `stage-compute-3` (Rust): `debug-lines` only, a leftover `eprintln!` in `cargo-pass` (red on live, judged because the file is touched). Line removed in the stage, landing again from 01:45. Rust gate and tests passed.

- 17:28 `registry-keeps-keys` alone: `lock-sync`, red on live for every stage (three `bun.lock` listed removed `nest` packages; regenerated), and five test doubles lacking `keys` (added).
- 18:40 batch 1: undeclared `meshRemoveHeldEvidenceV1` in `births-census` (declared); `registry-keeps-keys` and `mcp-level` were also wrongly blamed for red-on-live lines (fix in `batch-blame`).
- Batch 2 left out `bundle-b`, `health-rest`, `agent-mesh-receiver` on stale bases (rebased by hand; a stale path written by an earlier stage of a chain is never merged, fix in `batch-blame`).

- Batch 3 rerun left out: `bundle-b` (type check, remote-operation client), `landing-speed` (type check, overlay module), `health-rest` (tests, compile-health tickets), `agent-mesh-receiver` (needs `health-rest`), `any-absent` (shares files with `bundle-b`).

## Waiting

- Open data-safety finding (from native): the daemon test `a_mass_delete_pauses_until_the_operator_confirms` fails on unchanged sources: deletes reach the second replica while the delete breaker has paused publishing.

- `mcp-idle-release`: stage tests 12/0 and 5/0. Real run failed before the first call (stage overlay has symlinked lease databases, `repo dependencies ensure` failed there). Not landed until a real run reports SUCCESS.
- `held-puts-publication`: nothing to land, identical to live.
- No stage may change facts of the seven contract files.

## Speed

70 to 90 minutes per landing on the hub: overlay walk, memory queue, fleet store unreachable from the gates (nothing ran on workers). `landing-speed` (overlay walk, `result-landing-speed-2026-12-24.md`) is in batch 3.

## Needs the user

- For information: the live capacity sampling test that needs `paged_swap_bytes` was itself last published by g1-m03 (the hub took back m03's row change, not the test). Native dropped its repair stage that reused reverted m03 code and is rewriting the code from the live tests alone; no decision needed for that.

- Unchanged from the handovers: `hub-store-reclaim`, lock group 3, anything from g1-m03.
