ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H169/stage (gate check pending (train)). Supersedes H142 slice 2 (it contains H142/stage's land files, rebased by hand onto it; do NOT land H142/stage as well). Land order: H142/stage-worker (slice 1, unchanged) -> H169/stage. Then reload nothing: all roles reload by closure within 15 min.

# Result H169: landing cadence derived from what a landing invalidates

## Where the slot lives
`🚉️land/🔣️.json` `slot` {minutes 0-10 hourly, overrun 15, exempt /🧪️tests/ and .md, boundBasenames Cargo.toml, package.json, 📋️project.json} + `areas[].slot` (everything under 🏗️build, ⚡️caching, 🏃️process). `🟦️.ts` landAreaOfV1/landSlotStateV1/landSlotOverrunV1; `🧭️flow`: after the gates it waited for minute 0-10 and then ran ALL gates again (before H142). So "slot-bound" = every non-test, non-doc path in those three trees plus manifests anywhere.

## Reasons table
| reason (source) | still valid? | evidence |
|---|---|---|
| Landings in build code restarted every worker's workspace stage; Ready 9 -> 5 (brief 01:40 11/27, wave 1125) | Mostly no | H80: stage input digest = 9 files of caching/bootstrap (tools: 2); stages pin code per attempt and stop only on a semanticsSources bump; roles reload by own closure. Residual: bootstrap folder -> kept as declared fixed class |
| A whole graph read restarted on any build-system landing (freezes 08:15, 14:40, 16:50) | Only for files in the read's closure | H103 (live): read identity = import closure of host/custody/inference minus service folders (402 files, none in caching/process/resident); custody hands over only on a closure change |
| Roles restarting on new code | No | H80: agent/ready/pool/graph/spool run current closure <= 15 min after the first edit (quiet 2 min, max deferral 9); 12 of 15 origins converged 10 min after a slot; extra landings only coalesce |
| Worker replica convergence | No | H80 finding 2: apply p50 0.2-2 s, p95 1.3-14 s; only m14 (queue) and m05 (Windows) lag, a replica topic |
| Long builds / check duration vs slot | Self-inflicted | H129: checks of 8-13 min must end inside minutes 0-10; a slot wait forced a FULL recheck (live churn) -> 2 landings in 3.5 h, ~60 staged. H142 scoped recheck removes the recheck; closure admission removes the wait |
| Cache key-space churn (H55 08:00, H81 13:00 resets) | Rare, declared | Only landings that change key derivation reset the fleet cache; not derivable from paths: declare such areas `cadence: fixed` in the policy (done for bootstrap; no list of key code known to me) |
| Graph/lock contention in a slot | No | locks are held for the apply only (ms, landings.md "held 22-278 ms") |

## New policy (schema-first: `🧬️schema` Cadence, Admission, BatchResult; `🔣️.json` `cadence`)
- Classes per area/basename: `closure` (build, caching, process), `fixed` (manifests, ⚡️caching/🚀️bootstrap), none (tests, docs).
- `closure`: admitted when no running graph read (live holders of the graph door, with the closure of the read code and ETA from its progress) has a staged path in its closure; else waits until the read ends or maximumWaitMinutes 15; waiting is reported ("Waiting for pid N (cmd) to finish, expected end HH:MM; looking again in S s", also in the result as admission.waiting, en/de). Unreadable operations -> falls back to the fixed class.
- `fixed`: window 5 min of every 15 (was 11 of 60), overrun 5; declared values.
- After a wait only the H142 scoped recheck runs (nothing changed -> verdicts stand); without it the base check still refuses stale files.
- `repo land batch <stage>...`: up to 4 (declared) green, file-disjoint stages checked alone, admitted once, locked once (union of areas), each applied atomically with its own rollback id + landings entry; a failing apply rolls back the earlier ones. Left out with reason: red, bound-tests, overlap, limit, stale. Limitation: stages are checked individually, not jointly.
- Renames: result.slot -> admission; locks.slotQueueFile -> admissionQueueFile (landing.admission-queue); limits.maximumSlotWaitMinutes removed. Also changed: ops catalog + help fixture synopsis (batch), cancel-first test policy literal.

## Proof (idle workers, proof slot 3, released)
- Tests: admission 9/0 (g1-m10; includes the 600-case table vs independent CPython oracle `🐍️oracle.py`, injected clock), land 41/1 (g1-m02; the 1 = known overlay-only "dangling-import scan agrees with Python script"), cancel-first 3/0.
- Real land typecheck of H142/stage-worker + H169/stage in the live+stage overlay: pass (g1-m15, 42 s). Budget table verified restored.
- Not proven: operations tests against the changed catalog/help fixture (edited identically in both; train gate runs them); no live read observed (the door adapter is tested with injected holders; real closure test passes).
Proof folder, generated output and slot deleted. Scripts: T/🧰️scripts/H169/.
