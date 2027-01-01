# Memory booked twice after a restart: what happens, and how often (1 January 2027)

**What happens (trial with live's text, 10:41, two real processes, a folder of its own):** a command restarts and the new process takes over its grant of 700 MB. In five looks over 36 s every other reader counted **0** grants of it and removed its file; the holder writes the file again with its next sign of life, and the next reader removes it again. So its memory counts as free for everybody else for as long as it runs, not only for a moment.

**Cause:** `🎫️gate/🤝️handover` writes the new process number but keeps the start time of the process before. Number and start do not belong together, so it reads as a number used again by somebody else. Mended in `a-waiting-command-waits-outside-stage` (80f87f6c…).

**When it happens:** only when a command restarts WHILE it holds a grant: the tool's code or a source moves under a running command, or a compiler unit was killed for memory and the command starts again. Not with every command.

## How often? Not measurable from what the Macs publish
- `grants.json`, `memory.json` and `waiters.json` show only this moment, and they are written with the same reading that leaves such a grant out. The sign is missing exactly where it would be needed.
- 104 snapshots of 17 Macs in one minute: 707 grants listed, all with a living owner. That proves nothing, for the reason above.
- **Hub, today:** 20,144 stored runs, none took a grant over or was refused one. Most runs there are mesh calls, so it says little about Macs where people build.
- The output of the commands on the other Macs would tell ("took over the … grant"), but it stays there on purpose.

So whether it explains Macs that swap although the capacity says "room" stays **open**: possible, not shown.

**To know it from now on:** count takeovers in the gate and publish the number with the grants. Small, not built.
