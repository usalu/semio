# 🪶 small-calls-have-their-lane: retired for now (30 December 2026, 22:30)

Decision of the main session, on the figures of the replay over 14 workers (`small-calls-replay-all-machines-2026-12-30.md`). The stage `small-calls-have-their-lane-stage` does NOT land. It is kept, nothing is deleted.

**The idea.** Resident services fill the 1,024 MB lane that is kept for small calls. The stage made the lane 256 MB with a limit of 256 MB per call, so that services no longer count as small, and booked inline scripts (`python -c`, `node -e`, `bun -e`) as a small query instead of a general command.

**Why it is retired.**
- Of 57 waiting calls seen, it would let 3 start earlier and put 2 back. It keeps 256 MB free where nothing is kept today.
- The light front lets 22 start and puts none back (about 1.9 GB of bookings less per machine). Both together: 20, so the lane then costs two.
- No call of 256 MB or less was waiting at all.
- `command` and `test-file` would lose the promise to start past a waiting head; a replay of moments cannot measure that.

**What was right in it.** The installed program reads the new policy and `capacity run` works with it (`capacity-run-new-policy-2026-12-30.md`). The booking of inline scripts by their real need (peaks of 6 to 79 MB against 1,024 to 2,048 booked) stays a sensible change; it touches a contract file of the installed `repo` and stands on the native release list.

**When to look again.** When the light front has run on the workers for some days: repeat the replay (`small-lane-replay.ts` and the scripts named on its page). If small calls still wait then, the lane is the question again.
