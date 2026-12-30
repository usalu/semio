# 📮️ `repo replica status` from the daemon's summary (prepared, not compiled, not applied)

**Why.** 15 to 25 s and 1.6 GB: about 78 % file-system calls on the NFS store (every segment listed and statted twice; 23 origins, 18 retired, 192 segments), the state load about 8 % of the time and all of the memory. Goal: under 300 ms and 50 MB.

**What.** The daemon writes `.cache/f/replica-summary.json` with every status record (20 s) and when it stops: its counts, and the store facts gathered on a thread of their own every 60 s. The command reads that file and never the state or the store. The command never touches the store. Without a daemon it shows the last summary and says its age; a missing or broken one is said (en/de), as are store facts older than 180 s. `reachable` is what the running daemon's health record says and null ("not checked") otherwise; preflight fails only on false. `--store` only names the store: facts gathered for another store are not shown. `--deep` still loads the local state.

**Apply.** `python3 -I port.py` checks, `--write` applies; after turn 7, on top of a3eb3d2cd73e5406e's replica patches. It refuses when `📊️facts/🦀️.rs` changed.

**Changes of meaning.** `queue.incoming` is the daemon's apply queue (before: manifest rows that differ from the files). `files` and `incoming` are null without a summary. Store ages are those of the last gathering. The status record no longer stats the store.

**Cases** (`files/cases.json`): daemon, no daemon, old summary with and without daemon, no file, cut off, other version, missing count. Two more for the age of the store facts. The Python oracle agrees on all ten.

**Open.** Compile and test; measure time and memory against the goal (the `git` and `disk` facts and `lost`, 1,265 files, stay local work); the TypeScript status is unchanged.
