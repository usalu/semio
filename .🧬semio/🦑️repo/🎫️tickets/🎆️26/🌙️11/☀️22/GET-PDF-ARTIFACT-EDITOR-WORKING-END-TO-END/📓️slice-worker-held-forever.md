# Slice worker held forever ("Reading the project graph slice (2916 s) ... held by the host")

Slice pool: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs` (below `P`).

## Root cause

The worker was never waiting on the host-capacity gate. The pool itself had stopped it with SIGSTOP (`pause("SIGSTOP")`) and then lost the only code path that continues it.

1. `judge` (P:140, branch at P:149, the "patient denial" branch) parks a worker whose footprint exceeds its grant while a growth denial cools down: `if(!parked){parked=true;claim(true);pause("SIGSTOP");}return;`. The native reservation's `grow` is `resize`, which always rejects (`slice-pool/🧵️process/native.ts:34,111`), so every growth request is a denial and parking is the normal path after the first one (`growth.cooldownMilliseconds` = 120000, `patientDenials` = 3).
2. The only places that ever continue a parked worker are that same branch (after the cooldown: `parked=false;grow(...)`) and `finish`. The branch is only reached while `megabytes > granted*overGrantBasisPoints/10000`.
3. A stopped process is compressed by the OS. Its observed tree footprint drops (the 26 MB RSS seen). The next sample fails the condition, the branch is skipped, `parked` stays `true` and nothing ever sends SIGCONT. This is the lost wakeup: the cooldown ending and capacity freeing are never re-evaluated for a parked worker.
4. The worker is silent, so the quiet notice appears (`host-slice-owners-worker-quiet`, set at `🏛️service/🌐️host/🟨️.mjs:413`, the text in `🧬️schema/🔣️.json:2079`) and the reported wording "held by the host" is only a guess. The warden log is empty because the warden did not suspend it; the pool claimed it with `stopped:true` (P:124 and the park branch).

SIGTERM is ignored because a stopped process only receives pending signals when continued; SIGKILL is the only signal that acts on it. Also `finish` (P:109) continued only a worker in `holding` (plan-held), not a `parked` or `growing` one, so a cancelled or timed-out load would send SIGINT (`🧵️process/🟨️.mjs:67-73`) to a stopped process and rely on the SIGKILL grace.

Secondary lost wakeup (same family): `grow` (P:126) awaited `reservation.grow(...)` and relied on it honouring the `waiting.signal` abort after `growth.waitMilliseconds` (90000). A gate that ignores the signal keeps the worker stopped forever because the `.finally` that sends SIGCONT never runs.

Audited and not defective: the grant of the terminated predecessor (pid 50953) is released through `claims.release(worker.pid)` and `reservation.release()` in `finish`'s tail (P:109); `host-capacity` gate/growth-worker (`🎫️gate/🌱️growth-worker/🟦️.ts`, EOF-driven, bounded kill after `commandTimeoutMilliseconds`) holds no waiter that could miss a wakeup. I did not run the system, the diagnosis comes from code reading plus the reported symptoms (idle threads, tiny RSS, SIGTERM ignored, SIGKILL fixes, no warden entry); the compressed-RSS step is inferred.

## Fix (patch: `slice-worker-held-forever.patch`)

- `unpark()` helper (SIGCONT, `claim(false)`, `parked=false`).
- `judge`: before the branches, unpark when the cooldown has ended or the footprint is no longer over the over-grant threshold.
- `guard` interval (1 s, independent of samples, so also when the sample is missing or NaN): unpark when the cooldown has ended and no growth is in flight.
- `finish`: continue a `parked` or `growing` worker too, so the termination signal is delivered.
- `grow`: race the gate with `waiting.signal`, so the growth wait is bounded even for a gate that ignores its abort signal.
- Regression law `🧪️tests/🪤️parked-worker` with language-agnostic `🧫️cases.json` (footprint falls while parked, silent gate, cancel while parked) and a sqlite oracle for the over-grant threshold, in the style of `📈️grant-growth`.

The law's three statements map to the request: a waiter is continued within one evaluation (one 10 ms-1 s tick) after the wait cannot help it; the grant of a terminated holder is released (`released` assertion); SIGTERM can end a waiting worker (continue before terminate).

## Risks

- Unparking early at a falling footprint lets the worker run on above no more than its grant; the existing `plan-grant` and `plan-cut` verdicts still apply on the next sample.
- A late grant from a gate that ignores abort is not accounted (`grownMegabytes` unchanged); for the native gate (always rejects) there is none; other gates should honour the signal.
- The new test and patch were only checked with `patch -p1 --dry-run` (the repo build is running, so no tests were executed). Run `repo test` for the `parked-worker` and `grant-growth` laws after applying.
