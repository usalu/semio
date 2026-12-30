# 🛑️ Stopping sync on another machine, by a person at that machine

Read from the live source on 23 Dec, about 04:50. The macOS/Linux commands were tried in a scratch folder on this Mac; the Windows commands were NOT run. Nothing here was tried on another machine. A machine may run older code than this tree; then the details may differ.

## In short

1. Write the switch file (below). Do not kill the daemon and do not shut the machine down to stop sync.
2. The daemon reads the switch between two turns. A change set whose files are already being moved is finished first; one that is still being prepared is finished or dropped whole.
3. Wait until the check says `sync-paused`. Then look for open sets.
4. Stop all machines, not only some. Stopping one harms none of the others.
5. **Do not switch any of them on again** before the repaired version is there. Switching on is the dangerous moment, not switching off.

## 1. Switching off

`repo replica sync --off` does **not** exist in today's native `repo`: it answers `Unknown subcommand "sync"`. What works is the file that every implementation reads. This Mac was switched off with the same content.

First let running agents and builds on that machine come to an end and wait about a minute, so that the last edits still reach the others. Edits made after the switch stay on that machine only.

In the root folder of the repository, macOS or Linux:

```bash
printf '%s' '{"version":1,"enabled":false,"intent":"deliberate"}' > .cache/f/sync.json
```

Windows PowerShell, in the root folder (not run by us; it writes without a byte order mark):

```powershell
[IO.File]::WriteAllText("$PWD\.cache\f\sync.json", '{"version":1,"enabled":false,"intent":"deliberate"}')
```

`deliberate` matters: the healer switches only a `temporary` pause on again by itself. But another machine can still send the order `sync-on`, which in today's code does not look at the intent. So look again after some hours whether the file is still there.

### Does it finish the current set?

Yes, if the process is left alone.

| Implementation | What the source says |
|---|---|
| Rust | The switch is read at the start of a turn (`🏃️daemon/🦀️.rs:415`, at most every 250 ms). `commit_set` asks for a stop only while it prepares files (`🧳️engine-sets/🦀️.rs:157`), never while it moves them |
| TypeScript | The switch is read at the start of a turn (`🔁️replica/🟦️.ts:4889`). `commitSetV1` moves all files in one uninterrupted step |

A turn can take long, so the pause may come only after minutes. Do not help it along: a kill, a crash or a power cut while files are being moved is exactly the case that can lose files. The supervisor itself kills a daemon that does not answer for a long time (`stallMs` 300,000), so an open set may exist already.

## 2. Checking on that machine

**Is it paused?** Run this a few times; `step` must read `sync-paused` most of the time. The file must be seconds old.

```bash
grep -o '"step":"[^"]*"' .cache/f/boot/beat.json
```

`repo replica status --json` with `"sync": false` only says that the file is there, not that the daemon has paused.

**Was a set left open?** Every set has a line when its move begins and one when it ends. The command lists those without an end; `0 open` is good. It only reads.

```bash
awk '{e=$0; sub(/.*"event":"/,"",e); sub(/".*/,"",e); i=$0; sub(/.*"id":"/,"",i); sub(/".*/,"",i); if(e=="set-applying") o[i]=1; else delete o[i]} END{n=0; for(i in o){n++; print "open: " i}; print n " open"}' .cache/f/sets/ledger.jsonl
```

**Are there leftovers beside the files?** This must print nothing:

```bash
find . -name '.*.set-*' -not -path './.cache/*' -not -path '*/node_modules/*' -print
```

If a set is open or a leftover is there: change nothing, keep the machine off, and keep `.cache/f/sets/` complete. `.cache/f/sets/<id>/undo/` holds the old files, and the line of the set in `ledger.jsonl` names its paths. Do not delete the leftover: it can be the only local copy of the old content.

**Are files missing?** `repo replica verify` compares tree, own list and store and names `missing-local`. While a daemon runs, it asks the daemon and waits up to one hour for the answer; whether a paused daemon answers was not tested. It reads the whole tree. So it is for later, not part of stopping.

What these checks cannot show: an edit that was destroyed between check and swap leaves no trace. Only the person's memory, an editor's history or a backup helps there.

On this Mac: 3,063 sets begun, 3,063 ended, 0 open.

## 3. Is it worse to stop only some?

No machine that is stopped makes the others less safe: it publishes nothing more, and its last published files stay in the store. But stopping only some does not solve the matter:

- Every machine still on can still hit both faults, and a wrong delete published there reaches all others that are on. It does not reach a machine that is off.
- The two groups drift apart. The longer it lasts, the more edits differ when they come together again.
- Compaction does not wait for a machine that is off (`🗜️compaction/🦀️.rs:181`). Segments are kept 14 days (`🗺️topology/🔣️.json`, `retentionDays`). A machine that is off for longer may have to start from a snapshot.
- A machine that is off still writes its own status to the store. The write into the tree while off (held release) is bound to `g1-server` alone.

So: stop all, close together, in any order. If only some can be stopped now, first those with the most running work, since they apply and edit the most, and Windows machines, where a file cannot be swapped in one step.

## 4. Afterwards

Do not remove the switch file and do not run `sync --on`. With today's code, a machine that comes back may publish old files over newer ones, as on 22 Dec at 05:45. Coming back is described in `switch-on.md` and needs the repaired version on every machine.

Until then, work done on a machine that is off stays there and must not be thrown away.
