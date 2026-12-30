# 🌙️ State at 04:00, 30 December

**In short:** no whole graph on the hub until the user has restarted `fseventsd`; swap stands above the line at which a read may compute anything. A rule holds the next read back and lets it begin by itself afterwards.

## First thing in the morning, for the user (password; not tried here yet)
1. Save the evidence, reads only: `sudo lsmp -v -p $(pgrep -x fseventsd) > ~/Desktop/fseventsd-listeners.txt`
2. Restart the service: `sudo killall fseventsd`

**NOT NOW (main session, 05:57): no restart of the whole Mac; six workers would restart their sync and could send old texts. See point 5a of `for-the-user-2026-12-30.md`.**

**Easier, if nothing speaks against it: restart the whole Mac** (Apple menu). At 03:45 three system services held about 52 GiB together: `fseventsd` 34, Spotlight 10 (4.3 at midnight), `nesessionmanager` 8. One restart settles all three. Run command 1 before it. Please read `for-the-user-restart-2026-12-29.md`, part B, first: the workers are without the shared store meanwhile.

**If Spotlight grows again afterwards:** System Settings > Spotlight > Search Privacy, add `/Users/Shared/semio-store`. Our own "never index" mark does not keep it out reliably there: it listed 97 files that our machines rewrite all the time. That this is the cause of the 10 GB is not proven.

## Landed this night
Announced owners first, 16 at once · give-way time from the graph part · longer wait after a miss · newest names first · no read while swap is full · run records go when the disk is short · a lost worker says how it ended · closure files packed · run records packed, never twice · type check cache cleans itself · a read may prepare 40 minutes.

## Proven, waiting for the lander
| Stage | Checksum |
|---|---|
| `old-image-retirement-goes-stage` | c1293d7276075ba4 |
| `refused-compile-is-named-stage` (native list) | 7ec31c06b4056045 |

## After the restart, in this order
1. Look whether swap falls below 18 GB; then the service begins a read by itself.
2. Measure file events again: before, at once, after 10 and 60 minutes.
3. One trial of `repo fleet run graph` on a calm 16 GB Mac (`whole-graph-on-a-worker-2026-12-30.md`).

## Open with me
- Types of all stages of this evening and night were not checked by me.
- `🎣️fetch-first`, last test: looks for a sentence that is no longer in live; to be repaired.
- Why the read's parent does much of the looking itself.
- The waiting line does not name the read (partly native).
- The command inputs per project are not measured; the first step of the record design.
