# Fleet Process native check recheck

Run `20261228T044659114Z-45828-kl2b2h` requested the one Process3D Cargo workspace `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d` with `cargo check --configuration=prototype --lib` on any eligible cargo worker. It exited 2 before worker selection or compilation: the local applied replica cut was older-generation, stale or missing. The front door also reported a v10 reader against a v11 ledger row and fell back to the last sealed group. `fleet why-not-ready g1-m12` separately reported its setup readiness unverified, with an 8510-minute-old readiness-loop record despite a recent host report; host resource availability is not readiness.

At the bounded recheck, `replica status --local --json` reported native daemon PID 82358 ready, phase run, heartbeat 929 ms old. Full status reported no daemon counts, an unverified manifest and 337 stale-base-write holds; `.cache/f/replica-cut.json` records wall time 2026-12-28 04:37:42.783 UTC. A live heartbeat proves liveness but the available bounded status does not establish whether the sweep is progressing or stuck. The documented `replica verify` compares tree, local state and folded store; it is not documented as a bounded non-mutating cut publication. No sweep, confirmation, daemon restart or freshness bypass was attempted.

The exact previously attempted native source/retirement law is `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-plugin-host-configuration --lib structured_original_source_filters_and_retires_under_caller_custody`. The remote `cargo check` operation checks a workspace and cannot select that single test, so it is not a substitute. Its earlier run `20261227T090020295Z-34248-36z5gv` exited 75 before compilation. A current verified cut, a ready worker, and an authorized exact test route remain necessary; no duplicate test was started.

A bounded 60-second watch `20261228T045352464Z-56943-f4pzs2` observed 20 cut ages rising from 207400 to 264443 ms without an update or a fresh window. The contemporaneous fleet workers section returned no rows and the readiness answer was stale, so no eligible cargo pool was established. No second dispatch occurred; the generated watch output was removed and the input script retained.

## Paired readiness watch at 05:07 UTC

Read-only watcher run `20261228T050739185Z-78198-h8azry` sampled the locally validated replica cut 50 times over 150 seconds. Its age increased from 394,365 ms to 541,479 ms, with no age at or below 30 seconds; the watcher timed out with exit 2. At 05:09:40 UTC fleet worker status showed several ready records without Cargo withheld, including g1-m22 (record age 7 seconds, heartbeat 3 seconds), but the local freshness prerequisite was never satisfied in this window. No scoped Cargo check was dispatched. The generated sample file was removed.


## Fresh cut admitted at 05:18 UTC

The extended watcher `20261228T051633186Z-99128-xoth6m` validated a new local cut at 8,098 ms age. The same one-workspace Cargo check, `20261228T051839153Z-5219-ybh7n4`, passed the replica-cut gate and reached worker selection. It exited 2 before compile because the operation required 6,144 MB of eligible-worker headroom. It reported at most 5,034 MB on g1-m14 and lower values on the other candidates. The older installed runner still used its sealed fallback. No worker ran Cargo. This establishes a distinct admission limit after a real fresh cut.

At a separate sample, g1-m22's frozen native readiness check reported an unresolved `peaks` module. The local and four inspected peer live consumers and module files matched, including g1-m22. The report therefore identifies a frozen input or resolver issue rather than a live missing file. [Source audit](cargo-grant-peaks-audit.md)

## Paired watch at 05:22 UTC

Run `20261228T052212126Z-14889-834a86` observed a valid cut at 11,961 ms. The contemporaneous fleet host view showed g1-m12 above 6,144 MB, but its worker record withheld Cargo and reported `stage-failed`; no eligible high-memory worker was established in that fresh window. Follow-up watch `20261228T052236087Z-16006-nygf0w` timed out (exit 2) without another fresh cut. During that watch g1-m14 appeared free with 7,479 MB (host sample age 50 seconds), and its worker reported ready with Cargo not withheld; the validated local cut was then 150,122 ms old. The two conditions did not coincide, so no Cargo retry was dispatched. Generated samples were removed.

## Paired watch at 05:31 UTC

Read-only run `20261228T053149863Z-38977-7dyrk6` sampled 60 valid cut ages over 180 seconds, increasing from 101,089 ms to 278,237 ms; no cut reached the 30-second admission window (exit 2). Fleet reported g1-m12 free with 8,053 MB on a 14-second host sample, but its typed worker remained silent with Cargo withheld and `stage-failed`. The conditions did not coincide; no Cargo retry was dispatched. Generated samples were removed.

## Paired watch at 05:51 UTC

Run `20261228T055122081Z-95027-sqcw6n` observed a valid fresh cut, minimum sampled age 7,918 ms; follow-up `20261228T055341748Z-2183-r7x30b` timed out without a second fresh cut. At the fresh window the fleet host view showed g1-m12 free with 7,984 MB available (host age 0 s), but the typed worker record was silent with `stage-failed` and Cargo withheld; g1-server had 12,454 MB but was busy and had no corresponding ready worker record. No eligible worker was established, so no Cargo check was dispatched. Sixty samples ended at 87,286 ms; generated samples were removed.

## Paired watch at 06:17 UTC

Run `20261228T061754319Z-74735-2qoa6i` observed a valid fresh cut at 7,503 ms. At the paired fleet reading g1-m14 had 6,773 MB and a ready Cargo-capable worker, but scheduler headroom was false and the host was busy; g1-m12 was free at 7,620 MB but its silent worker withheld Cargo with `stage-failed`. g1-server was busy and had no corresponding ready worker record. Follow-up run `20261228T061940770Z-79462-yml5sg` timed out without a second fresh cut. The conditions did not coincide, so no Cargo check was dispatched. Generated samples were removed.

## Paired watch and dispatch at 06:44 UTC

Fresh local cut verified at 13,279 ms; g1-m14 was reported free with 6,775 MB (20-second host sample), ready Cargo worker and no capabilities withheld. No scoped Cargo run was listed. The authorized single `repo fleet run --on=any --capability=cargo --headroom=4096 --memory=4096 --seconds=1800 cargo check --configuration=prototype --lib` for the Process3D workspace was dispatched as `20261228T064441700Z-40949-93q3b2`. It read the cut, uploaded the action and exited 2 before compile: g1-m02 no-idle-machine; g1-m06 physical 3,882 of 6,144 MB; g1-m10 headroom; g1-m11 no-idle-machine and hub drained until 14:36 UTC. No retry. Generated samples removed.

## Pinned g1-m14 attempt at 07:27 UTC

Validated local cut was 20,699 ms old. g1-m14 host reported free and 7,008 MB (sample age 7 s), worker ready with no refusal or withheld Cargo (heartbeat age 0 s). One `repo fleet run --on=g1-m14 --capability=cargo --headroom=4096 --memory=4096 --seconds=1800 cargo check --configuration=prototype --lib` for Process3D workspace was dispatched as `20261228T072709730Z-41739-m8beec`. It read the replica cut but exited 2 while choosing the worker: `scheduler status is unavailable for g1-m14`. No action was uploaded and no compilation ran. No retry; generated sample removed.
