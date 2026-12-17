# Swap leak: who holds the stale swap on m10, m12, m17 (store facts, memory.json 14:47 to 15:07 UTC+1)

Source: /Users/Shared/semio-store/v1/origins/<origin>/memory.json (warden record, field others, foreign, subjects, lastAlarms[].host.ownership). Resident sizes only; the record has NO per-process compressed or swapped figures.

| host | swap used | compressed | owned share of compressed+swap at the kills | our managed subjects | biggest unmanaged residents (command: MB, processes) | foreign total |
|---|---|---|---|---|---|---|
| m10 | 15.6 GB, 54 MB/s out, critical | 11.0 GB | 11 to 26 % (2.4 to 4.0 GB of 15 to 21 GB) | 5.4 GB (bun-eval 4.0 GB: stale loader f4f42a1b, 785 s) | ChatGPT 7470 (52), `repo run repo-mcp:install` 4137 (3), `bun .../door/script.ts repo tools exec` 3334 (1), `sh .../fleet/entry/boot.sh run` 1715 (3), sidecar bun 753 (9) | 20.8 GB / 439 processes |
| m12 | 16.0 GB, 83 MB/s out, critical | 9.6 GB | 24 to 25 % (6.0 to 6.5 GB of 25 GB) | 7.7 GB (stage 4.1 GB) | ChatGPT 2396 (35), boot.sh run 1669 (3), fseventsd 1071, sidecar bun 595 | 8.1 GB / 352 |
| m17 | 27.9 GB, 0.5 MB/s (stale), normal | 4.7 GB | 3.5 to 8 % (1.2 to 2.9 GB of 35 GB) | 1.0 GB | boot.sh run 3191 (10), `git fsmonitor--daemon run` 2189, ChatGPT 1123 (16), Claude 536 | 9.4 GB / 360 |

Reading:
1. Most of the backing memory (compressed + swap) is NOT ours: the warden's ownership share is 4 to 26 %. The warden correctly refuses to cancel our work for swap it does not own (the unowned-compressed rule), but then nothing happens and the hosts stay blocked (m10 hold since 14:50, m12 hold).
2. The classes of the unmanaged residents: (a) foreign desktop apps (ChatGPT, Claude, fseventsd): never ours to touch; (b) our own long-lived processes that the warden lists as "others", not as subjects: `sh .../fleet/entry/boot.sh run` (replica entry tree, 1.7 to 3.2 GB), `git fsmonitor--daemon run` (2.2 GB), `repo run repo-mcp:install` (4.1 GB), `repo tools exec` door (3.3 GB), bun sidecars; (c) stale bun-eval loaders of old implementation snapshots (f4f42a1b..., up to 15,000 s old, m17 pid 33402).
3. m17's 27.9 GB of swap at 0.5 MB/s out and 7.8 GB available is pure stale swap (pages of long-gone or sleeping processes); only a process exit releases it, or the pages being touched again. Its stage was cancelled 3 times for "swap-ceiling" although the host was calm: a stage kill cannot free swap it never owned.

## Proposal (not built; MEM owns the warden, Rust twin, flight-bound)
Rule `swap-leak`: when swap used >= 8 GB (policy), the owned share < 30 % for 5 consecutive minutes and the swap-out rate < 1 MB/s (stale), the warden
1. samples per-process compressed memory once (macOS `top -l 1 -o cmprs -stats pid,command,cmprs`, Linux `smem -c "pid command swap"` or /proc/<pid>/smaps_rollup Swap) and records the top 5 offenders by command name in memory.json (new field `swapHolders`: pid, command, compressedMegabytes, class `own`|`foreign`);
2. never stops the running stage for it (the kill is useless), instead: class `own` offender older than 1 h and idle (CPU < 1 % over 10 min): recommends restart through the mesh heal verb (`heal restart <class>`: boot.sh run tree, git fsmonitor daemon (`git fsmonitor--daemon stop` restarts lazily), stale bun-eval loaders of non-current implementation snapshots); class `foreign`: finding only, with the command name and en/de text ("ChatGPT holds about N MB of swapped memory on g1-m10; quit it or restart the machine / ChatGPT hält etwa N MB ausgelagerten Speicher auf g1-m10; beenden oder Maschine neu starten");
3. if no own offender and swap stays >= 12 GB after 30 min: finding `swap-leak-reboot` (a restart of the machine is the only release); the restart itself stays an operator or `mesh` decision, never the warden.
Tests: a table of fixtures (the three records above) against a Python oracle and a Rust twin; en/de texts in the warden schema.
