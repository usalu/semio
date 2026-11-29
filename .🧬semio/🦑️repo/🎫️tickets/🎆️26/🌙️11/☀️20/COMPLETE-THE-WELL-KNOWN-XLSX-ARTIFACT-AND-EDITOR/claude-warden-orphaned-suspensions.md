# Warden: orphaned SIGSTOP suspensions

## Evidence
`~/Library/Caches/semio/host-capacity/warden/warden.log` shows five "stopped: its own source changed" restarts in a row (pids 30055, 50490, 51814, 53155, 86296) right after `suspended granted pid 89046/89071` lines that have no matching `resumed`. The only record of what a warden stopped was `state.json`, validated against the schema of the code that reads it.

## Orphaning paths found in `🔁️loop/🟦️.ts` (all reproduced by tests)
1. Handoff read the predecessor's `state.json` and skipped it unless it validated against the successor's schema (code restarts change the schema, the digest includes it): suspensions of a predecessor with another schema were never resumed. State was also not written at all when it failed validation, yet SIGSTOP was sent.
2. Exit/handoff resume used `ports.table().catch(()=>[])`: an unreadable table found no row, sent no SIGCONT and still forgot the entry.
3. The exit resume was gated on `mode()==="enforce"`; a switch to observe (mid-run or at exit) left stopped processes stopped.
4. A suspended entry whose subject vanished or was resumed by its owner was dropped without SIGCONT of its stopped members.
5. A crashed or SIGKILLed warden left nothing a later warden or any `repo` call would adopt; the live 4-minute-old warden never looked.

## Fix (invariant: a stopped process always has a live owner or a durable record that any process adopts)
- Schema `Journal`/`Suspension`/`Member`, policy `suspensionsDirectory`: `suspensions/<warden pid>.json` lists each suspended subject with every stopped pid and start text; written before SIGSTOP (a failed write means no suspension), rewritten after resume/cancel, removed when empty.
- `adoptHostWardenSuspensionsV1` (lenient read, no schema check): resumes members of any journal whose owner pid is dead or has another start text, then removes it. Run at warden start, every tick, and in `ensureHostWardenV1` (sync `ps`), so every `repo` invocation adopts.
- `resumeHostWardenSuspensionV1`: SIGCONT to recorded members verified by start text (falls back to `ports.start` when the table is unreadable) plus the current tree.
- Every exit resumes regardless of mode; switch to observe resumes at once; dropped entries release their stopped members unless the owner claimed the stop.

## Tests (`🛡️warden/🧪️tests/🟦️.ts`)
Journal before SIGSTOP and clean exit; table failure at exit; observe at exit/mid-run; journal write failure; vanished/owner-resumed subject; running warden adopts dead journal but not a live owner's; MOUNTED predecessor with an unreadable state file; MOUNTED ensure adoption with a reused pid. 70/70 pass (the ladder MOUNTED test failed once under load, passed in two reruns).
Unrelated: `🧱️containment/🟦️.test.ts` fails on `keepsProgress` (pure grant module vs fixture/oracle, edited by someone else).
