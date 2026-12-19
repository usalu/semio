# Ready suite round 4: whole `🚦️ready` test tree green

Run: every `*.test.ts` and every `🟦️.ts` under a `🧪️tests` folder of `🛰️sidecar/🚦️ready` (109 files), one file per process with the pinned bun 1.4.2, `SEMIO_LANGUAGE=en`, four at a time. First sweep: 16 files red. Last sweep: 109 of 109 exit 0 (the green-heal claim race, the containment suite and the scopes suite timed out only under load average 50 to 110 and pass alone).

## Verdicts (code or test drifted)

| Failure | Verdict | Fix |
| --- | --- | --- |
| `foreground.test.ts` (waits then starts; authored native background install) | code: the native stage never carried `backgroundInstallation` | schema `Stages.native.backgroundInstallation`, type `ReadyStageV1`, the foreground defer reads `installsBinary \|\| backgroundInstallation` |
| `🩹️degraded` rows order, `🎯️probes` stage list, `🔁️resume` (`diskRequirements` of every stage, outcome positions) | the `worker-status` stage was inserted after `dependencies` without its rows | degraded rows in plan order; `diskRequirements.worker-status`; probes and resume tests derive their positions from `READY_STAGES_V1` (`before(stage)`) |
| `🩹️degraded/loop.test.ts` (native retried at once, 4 calls instead of 3) | code: a success of another stage wrote `failure:null, attempts:0`, erasing the held failure of the degraded stage | a stage success keeps the failure and attempts of a different stage that still applies to the digest (`heldFailure`) |
| `🔁️resume` retry exit 75 (2 retries instead of 8) | code: the degraded idle poll (120 s) ignored the retry moment of the held stage | `retryWake`: while the verdict holds, the idle sleep ends at the `nextAttemptMs` of the degraded record (timer derived from the failure record) |
| `🛑️disk-guard` admission | code: a stage was admitted on a volume where the runtime guard would stop it at once | `readyDiskGuardFloorsV1` shared by `readyDiskGuardV1` and `readyDiskShortV1` (need never below the guard floor of a measured volume) |
| `green-disk.test.ts` | code: `diskWarden` port, code `disk-warden-hard` and the deferral were not wired in the loop | port `diskWarden` (real: `readReadyDiskWardenV1`), decision input `diskDeferred`, refusal code and EN/DE texts, `refreshKeepingWaitCodes` keeps that refusal while the worker stays ready and refreshes |
| `wrapper-disk.test.ts` | code: the wrapper ignored termination and the deadline while it waited for admission and did not defer at a hard watermark | wrapper handles signals and the deadline in every phase (receipt of an ended run without starting the child), defers on `readyWrapperDiskDeferredV1`, prints one bilingual line (`wrapperDiskDeferral`) |
| `green-signer.test.ts` | code: no signer refusal rule | `readyGreenSignerDelayV1`, schema `greenSignerRefusal` (pattern, 300 s retry, EN/DE), wired before the failure bookkeeping (not accepted, not counted); the green installer now says `this machine holds no fleet identity key to sign the receipt` when `greenSignV1` gives nothing |
| `warden-demand.test.ts` | code: the warden hold was asked with the floor only | `readyStageWardenHoldsV1(floor + learned need)` used by the real memory port |
| `resource-retry.test.ts` | code: no attributed warden peak | `readyWardenPeakMegabytesV1` (schema `wardenPeakRuns` 16) raises the learned need of a stage the warden itself ended |
| `💽️disk-recovery` unfit test | test: the failing collector was an image-relief writer, which the host order never runs | the failing collector is `cas-lru` |
| `🖼️image-guard` loop test | test removed: it asserted image-limited shorts (`partition`, `limitedByHost`, `readyImage*Refusal`) that the loop dropped with the directory partitions | file deleted; see open points |

## Open points

- `🖼️image-guard/🟦️.ts` (module and its own tests, green) is no longer imported by the loop, and the schema still carries `image-short`, `image-small` and the `imageNeedPattern`; the budget-dir work should either re-wire or delete them.
- Python oracles unchanged: the refresh oracle models only the patch state, the new keep rule is covered by a TS line in `🔄️refresh/🟦️.ts`.
