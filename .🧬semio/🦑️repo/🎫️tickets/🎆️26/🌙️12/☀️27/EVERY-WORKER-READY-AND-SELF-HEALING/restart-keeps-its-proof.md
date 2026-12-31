# A restarted readiness role keeps its predecessor's proof

Stage: `~/.local/share/semio/restart-keeps-its-proof-stage` (not landed). Times are local (CET) on 30 December unless marked `Z`.

## Cause of the `ready:false` window

Read from the live code (`🛰️sidecar/🚦️ready/🟦️.ts`, `…` below is that folder):

1. `createReadyStatusV1` (`…/🟦️.ts:916`) starts from an empty record: `waiting`, digest `000…`, `ready:false`. The liveness timer's `heartbeat` counts that record as owed and writes it before the loop has decided anything. The first real publication comes after the first `ports.digests()` (`:1056`).
2. With a held stage, a capability with an unanswered probe is kept only if the worker "offered" it at loop start (`:1033`), which is read back from `ready.json`. After an empty or not-ready record nothing is offered, so all ten are withheld until the probes answer.

That both happen on the machines is inferred from the code and from the records (digest `000…`, "the first probe round has not finished"); no single process was traced.

## Rule in the stage

- The local `state.json` gets `proof`: `published` (the last ready publication resting on the role's own evidence: time, installed generation, digest, `readyMs`, degraded record) and `round` (the last finished probe round: time, generation, fault per need).
- Every publication that is not ready removes `published`, including a failed loop.
- A new role's first record is `published` while it counts: same installed generation and at most 30 minutes old. It is revoked at the next heartbeat once it stops counting.
- Until the own probes answer, a counting `round` supplies the answers. Each own answer replaces its carried one at once. A failed probe stays failed. Unknown, too old or another generation withholds as before.
- A held worker's `published` carries the time of its own probe round, and publications made only from carried answers are not recorded again, so evidence cannot renew itself across restarts.
- No new field in `ready.json`, and its schema is unchanged. The limit and the record's schema are in their own file `🎒️carried-proof/🧬️schema/🔣️.json`, because `🚦️ready/🧬️schema/🔣️.json` is compiled into Rust (`include_str!`).
- The existing `offered` mechanism is unchanged (it has no age or generation bound).

### Age limit: 30 minutes (the task proposed about 15)

The limit measures the age of the predecessor's evidence. A round is repeated every 10 minutes and may itself take 9 by its own timeouts, so evidence can be about 19 minutes old at a healthy restart, before the successor has proven anything. The observed `g1-m06` round took far more than 9 minutes. The price: up to 30 minutes of serving on the predecessor's word when the successor cannot probe at all. A first round that outlasts the limit withholds again (tested).

## Window lengths (measured)

`🗑️generated/ready-flaps.jsonl`, 18:12:14 to 19:36:47, sampled every few to some tens of seconds, so each length is approximate. Counted: a change from ready to `waiting` under a new pid, until ready again.

- 64 closed windows: 5 s to 316 s, median 10 s. The longest was `g1-m06`, pid 41431.
- One window still open at the last row: `g1-m06`, pid 197, 281 s so far.
- Not in those numbers because it began before the first sample: `g1-m06` pid 48837, started 18:09:02, first sampled ready at 18:27:18 (about 18 minutes).
- Coordinator's earlier figures: `g1-m18` 20 s, `g1-m02` 41 s, `g1-m11` 36 s, `g1-m16` 85 s, `g1-m20` 91 s, `g1-m17` 266 s.

## Why a first probe round can take more than 9 minutes (`g1-m06`)

### From the code

- The four needs run in parallel (`…/🩹️degraded/🔬️probe/🟦️.ts:32`), the commands of one need one after another (`:34`), each with a 180 s timeout (`:5`, `:20`). `toolchain` has three commands (`cargo`, `rustc`, `bun --version`), so a round may take **540 s with nothing but hanging commands**.
- The probe code waits for no capacity grant and no lease before it starts a command. What the `cargo`, `rustc` and `repo` launchers on the worker do before they answer was not read.
- **Each probe counts at once, not only the whole round** (`:39`): `doctor`, `leases`, `cache` and `clean` need only `repo` and are served when `repo --version` has answered. This already works on live code, so there is no red test for it; a test pins it.
- But an answer is only **published** by a loop turn. The held wait notices a changed answer (`…/🟦️.ts:1476`) and then runs a whole turn (from `:1056`) before it publishes. While a stage runs (`await ports.run`, `:1323`), the verdict computed before the run is not recomputed.

### From the machine's records (`/Users/Shared/semio-store/v1/origins/g1-m06/`)

- `sidecars.json`, lines of the readiness loop's lag watch: the event loop stalled repeatedly, for 5 to 46 s, several times back to back (about 27 s each between 18:16 and 18:18; again 7 to 35 s around 19:36). The other machines read (`g1-m16`, `m17`, `m20`) show stalls of 2 to 29 s.
- `ready.json` at 18:21: started 18:09:02, all ten withheld, `missing: null`, `nextAttemptMs` 18:16:17 already past, `updatedMs` 18:18:10.
- At 19:36 a later process (pid 25315) again withheld all ten with the same text.

### Inferred, not established

- With the loop blocked for most of the time, child process exits and the 180 s timers are handled late, so a round is no longer bounded by 540 s, and each turn that would publish an answer is slow.
- From `nextAttemptMs` minus the held poll of 300 s, the last decision was at about 18:11:17 (135 s after start). The 18:18:10 write was then a heartbeat repeating it, not a new verdict.
- Since `repo` alone would have freed four capabilities, either `repo --version` had not been seen to answer or no later turn published it. Which of the two is not known.
- The machine's macOS grant is unsettled; reads or launches that macOS parks would explain hanging commands. Nothing read shows it.

### Not found

What runs synchronously during the stalls (`digests`, launcher checks, process listings and the other timers in the same process are candidates only). No record of the probe child processes (start, end, exit) exists in the store or was found in any audit record, so which command was slow cannot be said. No speculative change was made. A next step would be to record each probe's duration and the stalling call on the worker.

## Evidence and what was not run

**The green run is red: the stage must not be landed as it stands.** The official runs are the coordinator's, not mine; I read their logs.

| Coordinator's run | Result |
|---|---|
| Red (`proof-red.log`, tests on live code, `restart.test.ts`) | exit 1: 3 pass, 9 fail |
| Green (`proof-green.log`, 12 files) | exit 1: two files with 11 pass 1 fail each, the other ten files without a failure |
| `would-promote.py` (`wp-restart.log`) | no verdict when this was written (still waiting for a slot) |

The two failures are `a capability whose own probe passed serves while the others are still unanswered` (`restart.test.ts`) and `a held native stage with nothing proven waits not ready, and serves as soon as a probe passes` (`loop.test.ts`, a regression).

**Cause, a fault in my change (read from the code and the failure output):** the held wait takes its reference with a fresh `ports.probes()` call instead of the answers the turn decided with. An answer that arrives between the two is taken for already published, so the wait does not wake until the held poll (5 minutes). With long turns on real workers this would happen often.

**Fix, not applied and not tested:** `restart-keeps-its-proof-wait-fix.diff` beside this file (the reference is built from the turn's own `own` and `round`). I left the stage untouched because its sum is in the hand-over. It needs a new sum, green run and `would-promote.py`.

No type check was run. None of the staged code was executed by me.

My own commands:

| Command | Result |
|---|---|
| `repo land checkout <stage> <🚦️ready/🟦️.ts> <🩹️degraded/🔬️probe/🟦️.ts>` | 2 paths staged |
| `python3 -I …/SATURATE-…/stage-reach.py restart-keeps-its-proof-stage` | `clean`, 8 files: contract 0, rust 0, native 0, worktree 0; 2 files count for the sync digest |
| `python3 -I …/FAST-LANDINGS-AND-TESTS/check-banned.py <test script>` | exit 0, 0 hits |
| `hub-slot.py worker-readiness repo --language=en stage test …` (first red attempt, two queued runs and a would-promote) | stopped while still waiting for a slot, no verdict |
| `test-on-m16.py … restart.test.ts` (twice, under `timeout`) | exit 124: `g1-m16` closed for disk (4.3 GiB), nothing ran |

The test script I had prepared is `restart-keeps-its-proof-tests.sh` beside this file (the new tests plus the neighbouring degraded, liveness, status-invalid, store-writer, resume, refresh, lock-hold and entry-import tests).

Not run: the type check, the diff above, Windows and Linux, a real role restart, any build.

`restart-keeps-its-proof-RED-CHECK-ONLY-stage` is a copy with only the tests and data on live code; it can be discarded after the red run.

## Does landing restart anything, and open risks

- The readiness role restarts on each worker (its code changes). No native file is touched, so no native rebuild is expected (inferred from `stage-reach.py`).
- **The first restart after landing still has the window**: the predecessor wrote no proof.
- A landing that also installs a new `repo` generation carries nothing, by design.
- Until the first turn, the carried record does not reflect a hold that the same landing added or a failure recorded since; bounded by that turn and by 30 minutes.
- A held worker whose probe rounds never finish (as on `g1-m06`) records no new round; its proof ages out and the window returns. The stalls need their own fix.
- A stage that runs longer than the limit without a loop turn lets the proof age until the next turn.
