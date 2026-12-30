# Brief: the healer stops repeating a disk collection that frees nothing

Stage to build: `~/.local/share/semio/healer-collect-pause-stage` (never edit the live tree; `stage.json` with `bases` = sha256 of live, `deletes: []`).

**Measured (last 48 h, audit rows of all healers):** collections of m07, m02, m20, m10, m18, m15, m16, m11 and others fail about once an hour with the same answer: 0.0 to 0.8 GiB freed, floor 24 GiB missed, the same blockers (`census-only`, `image-held`, `not-aged`). Cause: `healPlanV1` in `🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs` line 126 proposes `collect-disk` whenever free space is below the floor; the only brake is `cooldownMilliseconds` 3600000. The result of the last one is not considered.

**Wanted rule (policy in `🧬️schema/🔣️.json`, beside `collect-disk`):**
- After a collection that ended `failed` and freed less than `emptyBelowBytes` (1 GiB), the cool-down for this peer doubles with every further one in a row: 1, 2, 4, 8 h, at most `emptyPauseMaximumMilliseconds` (8 h).
- It ends at once when the peer has at least `emptyWakeBytes` (2 GiB) less free space than at the end of the last collection, when a collection frees more than the limit, or when the last one timed out or did not run at all (that is a fault, not an answer: normal cool-down).
- While it pauses nothing is hidden: one audit row when a pause begins (`held`, typed notice en and de: how much was freed, what blocks, when it is tried next), none per round.
- Healers take turns, so the rule must read the shared audit of all healers, exactly where `history` is built now; no new file.

**Stay consistent:** `healPlanV1` is a pure function shared with the Rust twin `🦀️.rs` and the Python oracle through the fixture. Change all three and the fixture; do not build, publish, approve or seal a native binary. Say clearly that the Rust twin takes effect only with a new binary, and check first which of the two (`🟨️.mjs` or the binary) the healers run now.

**Order:** `healer-check-before-replace-stage` (not landed) changes the same `🟨️.mjs` and schema. Bases are live, but prove by `git merge-file -p` on copies that both merge without conflict.

**Tests:** cases in the fixture first, red on old code, then green; list from `banned-check.py` holds. Heavy commands only through `hub-slot.py worker-readiness <cmd>`. Report: files, exit codes, counts, red evidence, `landing-renews-tools.py` result, what was not run. Write `healer-collect-pause.md` in the ticket.

**Never:** start a collection, delete a file on any machine, touch the store's `compaction.lock`, `deletes/` or `._*`, change a hold.
