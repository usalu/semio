# Capacity governor: an unachievable aged head blocked all backfill

## Root cause
`decideHostCapacityV1` (`🌡️host-capacity/📏️decision/🟦️.ts`) had two rules that hold smaller requests behind a head that does not fit:
1. `reserved` barrier (`hold()`, set when `reservable && !drains`): a waiter whose need exceeds what the host can give even if every grant ended (`drainedRoom`/`drainedBudget`: available + observed ledger memory - floor) blocks every request while any grant runs. Memory outside the ledger (Claude app, repo service, OS) keeps that figure under the need, so with a 1200 MB grant running for hours it never lifted.
2. head line (`head`/`headNeed`, `cost + headNeed <= free`, `queue-order`): the same unreachable head also refused every later request that did not fit beside it.
Observed: 7168 MB batch head, 6345 MB available, 1200 MB grant, 15 requests of 512-2600 MB held for ever.

## Fix
- `📏️decision/🟦️.ts:402` `line`: the head holds the line only while `headNeed <= min(drainedRoom, drainedBudget)` (achievable) or it waited less than `wait.agingMilliseconds`; line rule at `:427` uses `line`.
- `📏️decision/🟦️.ts:464` the `reserved` barrier is set only while the waiter waited less than `wait.agingMilliseconds`. The window before aging is kept deliberately: foreign memory can dip (the stored `foreign` starvation scenario reserves for a dip). After aging, a head that still exceeds what the host can provide releases the barrier, so backfill proceeds. Achievable heads are unchanged (strict barrier `blocked`, drained once the grants end: starvation guarantees of capacity-starvation.md kept).
- `HostEvaluationV1.reachableMegabytes` (= `min(drainedRoom, drainedBudget)`) is exposed (schema `Evaluation`, added concurrently by another agent: oracle fixtures already carry it).
- Wait line: `🎫️gate/🟦️.ts:335` `hostWaitingLineV1` appends message `waitingUnreachable` (schema `Messages` en+de, required+property) when the reason is memory and `need > reachableMegabytes`: says the request exceeds what this host can provide now, other programs hold the rest, close them or lower `--memory` to at most N MB, smaller requests run meanwhile. The permanent case stays the existing typed refusals (`never`/`starved`, `memoryUnreachable`, hold-and-wait).

## Tests
- New `🧪️tests/🚦️starvation/🪨️unachievable-head/` (`🟦️.ts`, independent `🐍️.py`, `🧫️fixtures/🔣️.json`), 3 cases. The oracle is derived from the contract, not the code: interactive requests pass a young batch head (interactive before batch), so an interactive stream is never held by an unachievable head (60 admissions in 1200 s, no barrier); a batch stream is held from `headOfLineSeconds` (60 s) behind the head and reserves from `bypassSeconds` (30 s) (nothing starts beside a running grant) until the head ages (300 s), then runs free (48 admissions, below the unheld 60); an achievable head is admitted at second 350. The audit finding C1 (oracle never blocks pre-aging) is addressed by the batch case; the interactive case equals the no-barrier count for the reason above.
- Real gate (`repo test-file`, no `SEMIO_HOST_CAPACITY=off`): unachievable-head 3 pass, exit 0 (ran on g1-m15). An earlier run on worker g1-m11 failed with the infrastructure error "A directory of the native tools is not a plain directory", unrelated to code, passed on retry.
- Real gate, one run of four files, exit 1: `handover` 9/9 pass (the earlier red was the off switch itself: its subprocesses printed "governor is switched off" instead of the takeover lines), `estimates` 16/16 pass (the `curveMegabytes` vector was fixed concurrently), `foreign-row` 4 pass 1 fail.
- `foreign-row` is red at HEAD, not by this change: the sha256 of the sorted Grant/Handover/Phase/GrantFormat schema definitions is `3e4faabd...` both for `git show HEAD:schema` and the working tree (identical definitions), while the fixture records `019f92fa...`. Raising `Protocol.grantFormat` and recording the new fingerprint is the owner's decision; deferred, not touched.
- Python decision port of `🔼️upgrade/🐍️oracle/🐍️.py` mirrors the aging bound of `reserved`; regenerated fixtures upgrade, followup, lend, blockers (`--check`: vectors equal the oracle). Note (audit C5): the Python and SQL oracles were changed together with the product, so their agreement is not independent evidence for the new semantics; the independent evidence is the new test's contract-derived oracle.
- Full sweep through the real gate (`capacity-starvation-run.sh`, 61 files) did NOT complete: after 7 files it waited 1600+ s with 768 MB requests "queue-order" behind an aged, achievable 4096/6144 MB head while 4-5 other grants ran (one for 7 h), i.e. the design's drain of an achievable head, not the unachievable case. Stopped, exit not meaningful. Gate-off sweep (not evidence for the gate): 57/60 with handover/foreign-row/estimates red, of which two explained above. Files passing under the real gate: unachievable-head, handover, estimates; the other starvation/backfill/priority/upgrade/blockers/followup/lend files passed gate-off only.

## Grant format raised (foreign-row)
- `Protocol.grantFormat` 1 -> 2 (`🧬️schema/🔣️.json:61`); the fixture `🪤️foreign-row/🧫️fixtures/🔣️.json` now has `current: 2` and records fingerprint `3e4faabd...` for format 2 (format 1 kept); fixture rows shifted (newer 2 -> 3, current-format-invalid 1 -> 2); the tests that write a current sidecar by hand (`🚪️gate`, `🎚️elastic-reservation`, `🔼️upgrade/👥️agents`, `🧾️blockers`) write `{"format":2}`.
- Readers: a row of an older format is isolated by `foreignHostGrantV1` (relation `older`), never refused: counted at its declared `reservedMegabytes` until its owner ends (live proof: `repo capacity status` lists the running format-1 grants as "older format 1 (this reader: 2) ... counted"). Consequence until old-code processes end: their grants are charged at declared size, not observed, so the live queue is tighter for a while (a 6675 MB graph-plan and the 7-13 h grants appear as held). Nothing is refused and nothing leaks; no migration code.
- Real gate, exit 0 for the run that included them: `🚪️gate` 34/34, `🪤️foreign-row` 5/5, `🧾️blockers` 6/6, `🤝️handover` 9/9, `🔼️upgrade/👥️agents` 12/12 (first batch, exit 1 only because of the stale "this reader: 1" text, fixed, and `elastic-reservation`).
- `🎚️elastic-reservation` stays red (1 fail, "converged live snapshot": unrealized 790 expected, 786 received). Not mine: its only change by me is the sidecar `{"format":2}`; the charge difference follows the concurrent retained-graph-plan bound in `📏️decision` (`GRAPH_PLAN_RETAIN_*`, test `🧊️retained-bound`), whose owner must regenerate the elastic oracle. Deferred with this evidence.

## Sequential real-gate run
`capacity-gate-run.sh` (one background job, one `repo test-file` per file, output `🗑️generated/gate-sequential.txt`, lines `EXIT <code> <file>`); results are listed at the end of this file under "Gate results".

## Open
Deploy as before. An achievable head whose drain depends on a grant that never ends (the 7 h 1200 MB grant counts as reclaimable) still holds the barrier; bounding reclaimable by grant age is a possible follow-up.

## Gate results

- EXIT 0 🚦️starvation/🟦️.ts
- EXIT 0 🚦️starvation/🌊️interactive-stream/🟦️.ts
- EXIT 0 🚦️starvation/🪨️unachievable-head/🟦️.ts
- EXIT 0 🪂️backfill/🟦️.ts
- EXIT 0 🚑️priority/🟦️.ts
- EXIT 0 🔼️upgrade/🟦️.ts
- EXIT 0 🧾️blockers/🟦️.ts
- EXIT 0 🌤️followup/🟦️.ts
- EXIT 0 🤲️lend/🟦️.ts
