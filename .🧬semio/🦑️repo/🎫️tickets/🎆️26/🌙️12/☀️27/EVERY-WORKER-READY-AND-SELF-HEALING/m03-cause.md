# 🔇️ Why g1-m03 names no cause for its failed build

Read-only, 27 December 2026, 19:05 to 19:20 CET. No restart, nothing changed on m03.

- **The record hides the cause.** `🔬️checkout-test/🩺️cause` drops every line that begins with `[capacity]` or `[implementation]` before it looks for a cause, and does not publish the exit code. Of the 59 `[implementation]` texts in `🏛️sealed/🔣️.json`, 58 come out as "it exited without an error line", also with "ENOSPC: no space left on device" or "SyntaxError" inside (run with the live function on the hub). `promotion-exit-cause-stage` repairs this.
- **The build has no disk floor.** With `SEMIO_REPO_SEAL=promote`, `🚦️trampoline` goes straight to the promotion, which has no disk check in `🏛️sealed`. The floor of 25.8 GB in m03's status does not stop it. Only a really full disk could, through a write error.
- **One silent exit because of the disk exists elsewhere:** `📟️refresh.ts:60` ends with 75 and no word while the disk warden says "hard" (below 16.1 GB, and then until 21.5 GB). It is the optional background refresh after a status command, not the worker's build.
- **Known about the failures:** no signal, no time limit. At 19:10 memory was fine (6.3 GB available, pressure normal) and 17.5 GB were free. The values at the times of the attempts are not known.
- **Open:** the real line. It is in the newest output under `.cache/f/runs` on m03, which the read-only verbs do not open.

# 🧩️ The segments files of g1-m15

A fresh read at 19:12: all three files on m15 are the new ones (`2e8bd5de`, `bd254251`, `ef47b68f`), the same as live, written 17:27. The old ones lie in m15's set-aside folder, with the event times of the publication at 15:53:57 to 15:53:59. So there is nothing to put back. `restart.json` and `restart.schema.json` are neither on m15's disk nor among the 59 set-aside entries since 10:00.

## 28 December: the reason is known, g1-m03 locks itself

- `promotion-failure.json` (first at 01:25): "command met a capacity ledger row of the newer format 11 (this repo executable reads 10)".
- At 03:53 four reservations are unreadable for live: the worker-status service (since 24 December), an interactive-service, a `run` and a `graph-plan` (about 30 minutes old). They come from g1-m03's own sealed tools (loader `baeee11c…`).
- Concluded: the tools were sealed while the schema on g1-m03 said format 11; the file was set back to live's 10 on 27 December, 18:21. The old tools write 11, the live code refuses it, so they are never replaced.
- Not helpful: closing one process (my first advice, taken back), installing `repo` again.
- Cure: `capacity-newer-row-stage` (lean-builds). Before it: ask who worked on format 11; the only copy may be in `.🧬semio/🦑️repo/⚡️cache/implementation` on g1-m03, which our verbs do not open.

### Checked at about 04:00

- No sent version of any file below `host-capacity` ever had format 11 (3,116 versions since 5 December; 11 only in test data). The file on g1-m03 was not set back on 27 December, 18:21: that was live's version of 14:55 arriving. So where the 11 comes from is open, and there is no direct sign of lost work.
- Old sealed states: the current one and the two before it are kept per entry (`keepPrevious: 2`), no limit in days.
