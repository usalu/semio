# 🔥 What keeps the hub busy (29 December, 13:12 to 13:13, 76 seconds)

Load 69, and 65 % of the processor time was spent inside macOS itself (13:08). Measured with `who-keeps-it-busy.py`, which counts short-lived processes about once a second; the system kernel is missing (`kernel_task` 123 % at 13:08).

| Share of one core | What | Can we take it away? |
|---|---|---|
| 107 % | `fseventsd` | not without your password; see the restart page and the proposal for self-healing |
| **137 %** | **two desktop apps that keep asking git about the whole checkout: GitKraken 71 %, the Claude app 66 %** (it lists all untracked files and compares everything for its diff view) | not by us: closing GitKraken on the hub is a click for the user. For the Claude app the likely lever is fewer open diff views; not tried |
| 75 % | `nfsd`, the store for all workers | partly: 32 threads are prepared, they shorten the waiting, not the work |
| 64 % | the Claude sessions and the small commands they run (187 new processes in 76 s) | yes: fewer loops that look every few seconds |
| 37 % | our graph refresh (`repo show projects`, running since 12:45) | perhaps: why it needs 25 minutes has not been looked at |
| 37 % | our sync | not today |

**Memory:** `fseventsd` 18 GB and `nesessionmanager` (7.6 GB at 12:01) are the two largest by far. Swap was 9.0 of 10 GB at 13:08.
