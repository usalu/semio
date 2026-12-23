# 🧊 Native readiness stage, 2026-12-22 22:17 to 2026-12-23 00:58 (hub clock)

## First, for the owner of install A: may workers adopt `be2ef157`?

`APPLY.md` says `be2ef157 was withdrawn at 15:3x`. Its signed receipt (generation `f13dd8e5`, filed 08:13) is still the newest one in `/Users/Shared/semio-store/v1/fleet/green/darwin-arm64/`, matches the live tree on all five contracts, and its dispatcher is what the hub's `repo` runs. A released worker may therefore adopt it. Please confirm or deal with it **before** `native` is released. The receipt was not touched.

**Outcome: the goal is not reached.** The native stage is held on every fleet machine, so it cannot succeed or be retried anywhere. No source file was changed, no install was run and no hold was touched.

## Why the stage cannot run

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds/🔣️holds.json` holds `native`, `fleet-host`, `worker-status` and `self-reinstall` with `released: []`. It was landed at 18:43 by the rollout recorded in `../SELF-IMPROVING-WORK-FLEET-WITH-WORKER-BLOCKER-REPORTS/`:

- Reason `grant`: daemon freezes coincided with these stages starting newly signed processes that need a macOS permission per machine (`APPLY.md`, "09:39: readiness hold landed").
- `stage-release-order-2026-12-22.md` (19:50): nothing is released until "fleet-freeze" says how to recognise a settled permission (asked 19:36, not answered), the hub promotion has passed and `cargo metadata --locked --offline` loads live.
- `APPLY.md` (19:5x): "install A" lands 2026-12-23 10:00, "no landings until 09:30 except install A itself". Processes of that rollout are still running on the hub (`night-report.py`, `rescue-loop.sh`), and its `HOLD` file is in place since 19:50.

Releasing a machine would raise macOS permission prompts (which this session must not approve) and may freeze its daemon. Editing release or readiness code would change what install A was staged against and re-run stages on workers.

## Replica lag or resolver (question of the task)

Neither a resolver defect nor a current fault. On g1-m02 and g1-m22 the named files (`run-record/active.rs`, `cargo-grant/📈️peaks/🦀️.rs`) exist now (checked with `repo fleet mesh call <o> listing`). On g1-m22 `peaks` carries an mtime of 15:27 while the hub's is 06:40. The closure reader (`native-build/📥️source/🟦️.ts`, `readRustSourceClosureV1`) resolves both declarations correctly by reading the code. Most likely the module file arrived after the file declaring it; that is an inference, not observed at failure time. The texts in `why-not-ready` are old faults that cannot clear while the stage is held.

## Other causes, measured on the hub

| Fault | Finding |
|---|---|
| Operation catalogue differs (m08, log 09:18) | Hub's authored and runtime catalogue agree now (`catalogueRuntimeFromTextV1`): not reproducible |
| Green generation `incompatible` (m20 log 07:35, top blocker g1-m13-256) | Newest receipt (generation `f13dd8e5`, binary `be2ef157`, filed 08:13) equals the live tree on all five contracts. The two older receipts differ in the host-capacity ledger. No new generation is needed for the current contracts |
| Held Cargo check exit 101 (m18, log 07:14), `repo-cache-custody` does not compile (m14, log 10:12) | See "Hub compile check" |
| m16 | Disk: dependencies image needs 27890 MiB, 19040 free (disk area) |
| m10 | `build:neutral-child` exit 124 (timeout), not analysed |

Open risk: `APPLY.md` says `be2ef157 was withdrawn at 15:3x`, but its receipt is still the newest one in `<store>/v1/fleet/green/darwin-arm64/`. The rollout owner should confirm whether workers may adopt it before `native` is released.

## Do `repo-cli` and `repo-cache-custody` compile? Unsettled

No result from any attempt:

- Local `repo cargo ... check` waited more than 17 minutes for capacity (hub load 47 to 75, swap nearly full) and never compiled; stopped.
- Worker check (MCP, 1200 s): `no worker had room`; the one candidate, m11, was not serving.
- Worker check (CLI, 23:18): `no ready checkout candidate for darwin-arm64`, then it started to run locally and failed at once on my argument (the positional is the workspace directory, not `Cargo.toml`). Not retried: the fallback would compile on the hub.
- Final worker run, 23:23 to 00:55, fall-back to the hub off, agreed with the fill-the-free-execution-slots session: nine attempts, **no worker ever took it**. Two waited about 30 and 6 minutes in the queue (only candidate seen: m11, `cooling`), one stopped on `no live replica cut`, the others ended at once with `no ready checkout candidate for darwin-arm64`. Nothing compiled, so there is no memory sample either.

To retry once a worker serves (both crates are in the root workspace, `.`; the variable stops the fall-back to the hub):

```bash
SEMIO_FLEET_RUN_FALLBACK=off repo fleet run --on any --seconds=1800 cargo check --lib .
```

## `revise_waiter` and `paged_swap_bytes`: implementation found

Both are in `~/.local/share/semio/land-ours-rollback/3f08bbea4d32/20261222-073301/`. They were not lost by accident: at 07:31 to 07:35 m03's wave in the native closure was reverted on purpose (`APPLY.md`, because live failed on `run_record::first_failure`). The tests that call the two functions stayed.

Staged outside the tree in `~/.local/share/semio/fleet-native-2026-12-22/stage/` (`repo land checkout` bases, nothing applied): `🎫️gate/📋️rows/🦀️.rs` (pure addition of `revise_waiter`) and the four `📡️sampling` files of the reverted version (`paged_swap_bytes`, the kernel page size and the Linux controller changes that go with them; `into_record` becomes `swap_baseline`). **Not compiled and not land-checked.** Because they were part of a deliberate revert, its owner should agree before they land.

`semio-framework-pixels-tiles`: the missing `🪡️write/🦀️.rs` exists since 19:07; not recompiled.

## `a-sync-hold`: which variant fits after install A

Install A is taken to be the `~/.ffab` tree (`APPLY.md`: "fleet-ready's package A was merged into install A"). If install A shrinks to `~/.ff` alone, this reverses: `~/.ff` leaves the seven files as live has them.

- `a-sync-hold` does **not** fit after install A: six of its seven files are different in `~/.ffab`.
- `a-on-install-a` fits, and six of its seven files already equal `~/.ffab`, so install A itself delivers them. Only `🩺️why-not-ready/🧪️tests/🦀️.rs` (the new Rust test) is missing there; its base still equals live. Land that one file after install A.
- `repo land check` of `a-on-install-a` (stage `fleet-native-2026-12-22/a-on-install-a-check/`) finished today with exit 2: 6 stale bases, nothing applied. That is expected before install A is live and says nothing about its content. No check can pass for it until then.
- Rust test on the install A base: not run. TypeScript: 16 of 16 as recorded in `a-b-status.md`, not rerun.
- That check ran while a land check of the cache-hits session was also running; mine stopped at the base comparison.

## `boot-schema-reads-fix` against install A

- Three of its files are also changed by install A (ledger code, breaker schema, module-hold; the ledger schema is not). All three merge **cleanly** (`diff3`).
- A clean merge is **not enough**: on the merged install A tree the law test fails. Install A's `🛡️resilience/🟦️.ts` reads `HoldsPolicy` and `FindingBoundPolicy` while loading, and `stage-live/` leaves that fix out.
- New stage beside it: `~/.local/share/semio/boot-schema-reads-fix/stage-after-install-a/` (19 files: `stage-live` merged, plus `🛡️resilience/🟦️.ts` and its test from `files-ff`, whose bases equal `~/.ffab` exactly). Nothing from it was put on live.
- Tested on an APFS clone of `~/.ffab` with the stage applied (deleted afterwards), with `bun test` directly because `repo` cannot run a tree outside the checkout: boot-read law, resilience and finding-text 50 of 50; durable with power-loss, delete-breaker and module-hold 40 of 40.
- Its Rust part (`🧳️engine-sets`, `🛬️engine-follow/🧳️sets`): **still not compiled**. Fleet runs take only the live checkout, where the change is not, and no worker had room. It has to be compiled when it is landed (the land check's Rust gate) or in the install A clone on a machine with room.

## Before and after

`repo fleet why-not-ready`, 22:19 and about 22:50: unchanged in substance. Held at a launcher check (`stage-held`): m02, m07, m13, m15, m17, m21, m22. Ready but not serving until promoted: m08, m11 and others. Degraded with an old native fault: m10, m14, m16, m18, m20. Loop not running or silent: m03, m04, m05, m06, m12. m01 and m19 are the operator's; m09 never wrote a record. macOS prompts approved: none.

## Decision needed

Whether, and when, `native` may be released, and by whom. Recommendation: leave it to the install A rollout (its release order starts with m20 and m14 after tomorrow's promotion) and re-run this task's measurement afterwards.

## Hub compile check, 2026-12-23 04:11 (hub clock)

Asked for by the coordinator after `fseventsd` was restarted. **No verdict on the two crates: the root workspace does not load.** Tree: `HEAD` `fc3819f4fcd` plus uncommitted replica changes. `Cargo.lock` unchanged (`--locked`).

- Command: `repo cargo --store=shared --configuration=prototype --parallelism=3 -- check --locked -p semio-framework-repo-cli -p semio-framework-repo-cache-custody`, exit 2 after 10 s, pressure 1, guard calm, 78 GiB free.
- Cause: `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml` (rewritten 04:04:34) declares 9 workspace dependencies without a package manifest: notices, paint, shapes, geometry-base, scene-core, editor-clipboard, editor-region-jobs, editor-gesture, editor-tool. Member crates already use these names. Still missing at 04:20.
- Install A's tree does not mention them, so it neither causes nor fixes this.
- No stage prepared: the missing packages belong to the crate split in progress. Blocker `g1-server-1334`.
- Waiting for the manifests; the check then runs by itself (guarded by `fleet-native-guarded-check.sh`), giving up at 08:45.

### 04:33 onwards

- The draw packages arrived on live by themselves at 04:33:01 (19 files, identical to those fetched from g1-m10; `fleet-native-fetch-draw.ts`). No stage was built. `cargo metadata --locked --offline` loads on live; path closure from the root: 1832 manifests, nothing missing. The two raster manifest versions differ only in member order.
- Comparison with g1-m10 (`fleet-native-compare-m10.ts`, taken 04:26 to 04:36, partly before the arrival): 132 drawing and 2 raster source files on g1-m10 were not on live and 15 drawing files were newer there. Nothing was copied. Live `canvas-pointer-down/🦀️.rs:73` declares `mod pen_session`, whose file is on neither live nor `HEAD`, so that crate cannot compile.
- `Cargo.lock` was changed by replication at 04:33 and 04:47.
- Check of the two crates, 04:37 to 04:51, 3 jobs: stopped by the rule "guard danger" (pressure 2, 40 GiB free) while compiling dependencies; no errors up to then, **no verdict**. A second attempt was withdrawn before it started, on the coordinator's word: it runs alone after `Fleet: raise the shared cache hit rate` has finished, at the latest asked about at 07:30, stop at 09:00.

### 07:28 to 08:06: verdict on `repo-cli`

- `repo cargo … check --locked --bins --keep-going -p semio-framework-repo-cli`: **exit 0 at 07:43**, live, `HEAD` `fc3819f4fcd` plus 951 uncommitted paths.
- `repo-cache-custody`: two refusals that are not compile results (07:29 `Cargo.lock` behind the manifests, lock arrived 07:29:41; 07:43 the manifest below). Third run through `repo stage cargo ~/.local/share/semio/svg-manifest-stage`, started 07:55.
- Since 07:42 the root workspace does not load: `IconRenderHost/…/📤️export/📐️svg/📦️packages/🦀️rust/Cargo.toml` missing on live, present on g1-m21 and g1-m07 (sha `8117405b11d6`), staged and not landed.
- Install A's release build is `--bins` of the repo CLI manifest for the host; no wasm32.
- Written under question 7 (7c) of `questions-for-install-a-owner-2026-12-22.md`.

### 08:09 to 08:24: both crates compile

- The SVG manifest reached live at 08:09:47; `Cargo.lock` then lagged until g1-m18's version at 08:14:35.
- `cargo check --locked -p semio-framework-repo-cache-custody` on live: **exit 0 at 08:23**. With `repo-cli --bins` (07:43) the compile question is settled: both compile.
- `repo stage lock --stale` (for the lock the coordinator asked to prepare, then withdrawn as not needed) failed after 523 s: in its overlay 80 of 296 lock files fail the lock check, and the first, `✏️s`, stops offline with "no matching package named `utf_types`". Cause not examined. Nothing was staged or landed.
- Removed my stages `svg-manifest-stage` and `lock-refresh-stage`.
