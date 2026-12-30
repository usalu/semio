# 🛡️ The memory guard must never vanish at a handover (design, 30 December, 06:05)

**In short:** the old guard leaves as soon as its successor has confirmed. It must leave only when the successor holds the lock. Nothing built yet; comes after TypeScript 7 (main session).

*Read in the code (`🛡️warden/🔁️loop/🟦️.ts`), and the hub's log and `handover-status.json`:*

- Lines 886 to 919: the old guard starts a successor, waits for its "ready", sends "arm", gets "armed", writes `released` and ends. The lock is freed only by its end. Between "armed" and the successor taking the lock nobody watches.
- Hub: `released` at 05:44:32 by pid 74072; the successor was gone; no guard until 05:47:52 (started by the main session). In the log before that at least six handovers failed, mostly by timeout, then "candidate-exited".
- `ensureHostWardenV1` (line 971): a process remembers "running" for `ensureMilliseconds`. After that it looks at the state and at the lock again. Why five waiting requests started none in 3 minutes is therefore NOT explained yet; look at who calls it while waiting.

**Plan**
1. The old guard gives the lock up in favour of the successor and stays as a watcher until the lock names the successor and the state is fresh. If that does not happen within the handover time, it takes the lock back and goes on with its old code.
2. After a failure: a new try after a growing pause, and one alarm (English and German) when three in a row failed, with the successor's last lines of output. Today those are lost.
3. A waiting request asks on every round whether a guard lives (no remembered answer).

**Tests:** a successor that ends at once, one that ends after "armed", one that never answers: each time a living guard remains and says so. Red on live for the second.

**To find out first:** why the successors time out. 100 of load and full swap make a start slow; perhaps the time allowed is simply too short here.
