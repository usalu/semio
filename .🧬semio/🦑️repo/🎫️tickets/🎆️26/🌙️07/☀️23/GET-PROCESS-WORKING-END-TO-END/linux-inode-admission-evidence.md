# Linux Readiness Inode Admission Evidence

The g1-m04 mirror records tools attempts 52 and 53 as interrupted, both with null inode growth. Attempt 53's status tail explicitly records the disk guard at 12,310 free inodes and a 15,000 floor; status waits for the memory warden. The contemporaneous 238,748-inode observation and later 12,226 observation imply a 226,522 net difference, but neither establishes that all consumption came from this stage, nor binds both readings to a persisted volume identity.

In ready/🟦️.ts, the supervisor intentionally sets inodesBefore to null when adopting an inflight stage (line 808); the timing written on completion therefore has null growth (line 829). The local inflight record (line 992) has stage, pid, start, exit and log paths and optional launch and watchdog evidence, but no inode baseline, volume identifier or origin. The disk guard hit is held in the local watcher's diskHit variable and attached to its result only after the cancel receipt is written (lines 1366, 1382, 1417, 1480); it is not persisted as typed evidence on the inflight record or timing. On another adoption, cancellation alone cannot prove a disk guard. The mirrored tail provides a human-readable guard event but cannot bind a baseline to a physical volume.

The admission estimator (lines 200–209) filters interrupted outcomes, requires a successful inode sample, and caps ordinary measured inode growth at the declared stage requirement. Simply restoring growth would therefore not prevent this loop. Broadly treating interruptions or parsed logs as disk demand would learn from unrelated cancellation or volume churn, and could create an unjustified admission block. Existing evidence does not safely support retroactive learning for attempt 53.

A focused follow-up should define a schema-validated launch-bound local receipt with the origin and stable filesystem identity, baseline free and total inodes, and stage identity, plus an atomic typed inode-guard stop record tied to that same flight and volume. A fresh supervisor should restore it only after checking origin, filesystem identity, schema, values and ownership; absent or mismatched evidence must remain unknown. Admission should use an explicitly bounded guard-derived net lower bound separate from the successful-run median, preserve the normal floor and collection path, and define expiration or replacement after success so unrelated writers cannot permanently increase the requirement. Windows and filesystems with unknown inodes must retain unknown behavior.

A language-neutral fixture should cover fresh launch then adoption, typed guard stop, different volume or origin, malformed or missing receipts, generic cancellation, other writers, unknown inode facts, and a later successful run. An independent reference implementation should calculate the expected bounded admission threshold from the same fixture. No worker intervention or owner restart was performed.

## Forward Implementation

The schema now defines a launch-bound inode baseline and a typed guard witness. A new stage records the origin, stage, launch digest, POSIX device, inode total and free count when available. The owned stop writes the witness with the cancellation before termination; terminal handling accepts it only with matching baseline and launch, current origin and device, an unchanged inode total, and an exit receipt at or after the recorded stop. Admission checks the current origin, stage, digest and device, retains the ordinary floor and caps the guard-derived net demand at the existing inode ceiling. A later successful stage clears the guard-derived demand. Unknown inode facts and non-inode cancellation do not produce evidence.

A JSON scenario table covers adoption-shaped replay, identity mismatches, missing inode totals, generic cancellation, later success and the ceiling; a Python numerical model and Ajv schema validation provide independent checks. The stage-completion suite also exercises adoption through a durable guard and exit receipt. Focused repo test and typecheck were requested and initially queued behind shared snapshot and capacity gates. TypeScript transpilation reported no syntax diagnostics for the changed source or tests.

## Focused Verification

- `SEMIO_LANGUAGE=en repo tools exec --light bun -- test ./.../🧮️inode-admission/🟦️.ts`: 2 pass, 0 fail; the Python numerical oracle and Ajv schema validator both passed.
- `SEMIO_LANGUAGE=en repo tools exec --light bun -- test ./.../🧾️stage-completion/🟦️.ts --test-name-pattern 'an adopted guarded stage carries'`: 1 pass, 8 filtered out, 0 fail.
- `SEMIO_LANGUAGE=en repo tools exec --light bun -- test ./.../🧾️stage-completion/🟦️.ts --test-name-pattern 'a physical launch persists'`: 1 pass, 9 filtered out, 0 fail. This launches the physical stage with measured facts, detaches its supervisor, adopts it, and triggers the inode guard.
- `SEMIO_LANGUAGE=en repo tools exec --light bun -- test ./.../🛑️disk-guard/🟦️.ts`: 4 pass, 0 fail, including a live guard stop and a successful stage with room.
- Strict `repo typecheck` for the readiness source and inode-admission test is still queued at the host capacity gate (4,096 MB requested); it has not executed. TypeScript transpilation reported no syntax diagnostics for source or tests. The earlier `repo test-file` request was cancelled while waiting for capacity, before it ran, and replaced by the light invocation above.

No worker was restarted.

## Current Remote Collection Scope

The signed fleet collection catalogue contains unit-cache, content-store, ticket-output, overlays and leaked-images only. Its unit-cache dry run estimates bytes under `.cache/b/r`; the 19:00 signed result reported zero, and it does not identify per-inode candidates. There is no signed dependency-generation class for the largest observed `.cache/b/d` holder or tooling class for `.cache/b/t`. The newer one-free-inode census does not identify an idle, unreferenced generation or its leases; it does not change the prior dry-run scope into an authorized deletion. The current supported automatic path is the worker’s owned preflight/recovery. No duplicate sweep, raw remote deletion or worker intervention was performed.

## Later Attempt Observation

The later g1-m04 readiness mirror reports tools attempt 55 running, with `containment:null`. Its 2026-12-03 20:57:20 UTC tools log sampled 386,888 free inodes of 5,966,400 while reporting actual funded-ownership list progress. This sample postdates the reported readiness start; the shared readiness record and origin directory did not expose a launch-bound baseline or typed guard witness. It therefore is not evidence that the adaptive inode receipt is active for this attempt. No recovery intervention was made.
