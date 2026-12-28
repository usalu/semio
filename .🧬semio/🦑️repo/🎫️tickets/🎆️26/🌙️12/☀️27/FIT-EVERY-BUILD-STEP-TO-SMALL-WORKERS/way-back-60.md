# ↩️ Way back from start program 59: number 60 with the content installed before 59

**Land only after 59 is live, and only if 59 fails.** It goes to every machine that syncs, and needs the user's yes.

27 December, about 23:00. Made and read, **not tried**. The stage was not run, and no start program was started.
Paths are below `…/🤝️shared-worktree/🔁️replica/`.

## The stage
`~/.local/share/semio/way-back-60-LAND-ONLY-AFTER-59-stage` (the name was free). `after: entry-guard-stage`. No other stage was changed.

| File | Content | Taken from | Base = what is live after 59 |
|---|---|---|---|
| `🥾️entry/🟨️.mjs` | installed 57 with one line changed to 60 (`69ff3cb2`) | `~/Library/Application Support/semio/fleet/entry/boot.mjs` on the hub (`eabfd0a6`, equal to its `entry.json`) | the file of `entry-guard-stage` (`0880c0a7`) |
| `🥾️entry/🐚️.sh` | the installed `boot.sh` (`3cd1f7b3`) | the same folder, `boot.sh` | live's `boot.sh` (`a5bc3d80`), which `entry-guard-stage` leaves as it is |

**Not in the stage, because nothing has to change:**
- `boot.ps1`: installed and shared are equal.
- `statfs` and `gate-closure`: the shared files in `🥾️entry/` are one-line re-exports. The installer copies the real modules, and those equal the installed copies today (`8ebad218`, `ebc92f3a`). Neither 59 nor 41 changes them.

"57" here means **57 as installed**, not live's 57. Live's 57 has 28 changed lines more, among them the hold check for native programs.

The old `WAY-BACK-from-the-new-start-program-stage` holds the same two texts. Its base for the program is today's live file, so it does not fit once 59 is in. Do not use it.

**Check the bases again right before landing.** If anything changed `🟨️.mjs` or `🐚️.sh` after 59, the stage is out of date.

## Where the number stands and where it is compared
| Place | What | Change needed |
|---|---|---|
| `🥾️entry/🟨️.mjs`, `export const bootVersionV1=NN;` | **the only literal** | yes, the stage does it |
| `🥾️entry/🟨️.d.mts` | declares the type only | no |
| installed `entry.json`, `bootVersion` | written by the installer | by itself |
| installed `state.json`, `bootVersion` | written by the start program and by `boot.sh` (from `entry.json`) | by itself |
| installer `installV1` | refuses a lower number; the same number with other content is refused too | the reason for 60 |
| `bootRefreshDueV1` | a running program restarts only for a higher number and another file | 60 > 59, so a running 59 hands over |
| boot channel | takes the number out of the program text of a pinned snapshot, and compares with the installed one | today's pin carries 57: idle |
| healer, `healAdoptVerdictV1` | compares a machine's `bootVersion` with the pinned one | pin 57: nothing to do |
| `verifyV1` | checksums of `entry.json`, not the number | none |

The tests under `🥾️entry/🧪️tests/` rewrite the number by pattern and name no 59.

## What else 59 changes
| 59 changes | With 60 | Left or undone |
|---|---|---|
| Start program: no default command, folder guard, one start while the lock is held, restore in its own file | gone. **`boot.mjs` without a command starts the daemon again** | undone |
| `🩹️gate-restore/🟨️.mjs` (new) | the old program does not use it. The shared file stays; on a machine the copy stays in `<entry>`, unlisted in `entry.json` | left, harmless |
| Hold check for native programs (came with live's 57) | **off again**, as today. It is also gone from the shared file: that published work has to come back as 61 | undone |
| `boot.sh` (live's, comes with 59) | the installed one again: the launcher mark is compared with the checksum of the launcher file. `identity-digest` disappears; only `boot.sh` and one test name it | undone |
| Tests, types, schema, the TypeScript twin of the entry | stay as 59 has them. **Entry tests will fail against 60**, and so may `🍎️launcher-first` | left; say so when landing |
| CLI files of `replica run` (Rust, schema, one test) | stay; they act only in a newly built native program | left |
| The sealed gate (`<entry>/gate`) and the installed mesh | 60 does not lower them. 60 refreshes the gate from the shared mesh of that moment and keeps a higher installed one | left |
| Boot channel pin in the store | not touched by either | left |
| A mesh 41 that landed meanwhile | stays. Its way back is 42, below | left |

### The launcher on Macs
- **The hub:** its mark is of the new kind (digest of the signing requirement). The installed `boot.sh` compares the file's checksum, so it does not accept it and starts `repo` from the PATH. That is what the hub does today.
- **Most workers (old-kind mark, as reported):** they go back to the launcher.
- A new permission question is not expected, since both are today's behaviour. Not tried.

## How it reaches a machine whose start program is broken
| How 59 is broken | Way | Needs |
|---|---|---|
| fails within 20 s | `boot.sh` runs `boot.prev.mjs` (the installed 57). Its daemon receives 60, and its check at start or hourly installs it | syncing on |
| runs, daemon works, behaves wrongly | the same check by the running daemon, within an hour | syncing on |
| its loop works but the daemon does not come up | the boot channel, from a pinned snapshot with 60 | **a publication** (seal and pin), a second yes |
| exits with 0 or 75 in a loop, or hangs (Windows has no hang watch) | gate `adopt <digest>` of a snapshot with 60 | the same publication, and a working mesh service |
| none of these | a person at the machine | |

After 60 is installed, the shim hands over by itself only if the running program still works. Otherwise: `restart-replica`.

## What stays different afterwards
- Every machine reports 60. The next real start program must be **61** or higher.
- **`boot.prev.mjs` is the broken 59.** If 60 fails early, the fall back is 59. There is no second way back prepared.
- A leftover `🩹️gate-restore/🟨️.mjs` in the entry folder.
- The shared entry program lacks 59's changes and live's hold check, while its tests expect them.
- The native program, the mesh, the sealed gate and the store are not changed by 60.

## What could prove it (not run)
**No test in `trial-59-41` proves 60.** What is there:
- `box.sh`, `profile.sb`, `probe.py`, `prove.sh`: the sandbox, and the proof that it cannot touch the installed fleet folders or the network.
- `trial-mirror.py`: builds a source tree of a stage over the checkout. It can build both `entry-guard-stage` and this stage.
- `trial-mesh.sh` / `trial-mesh.mjs`: mesh only.

The missing case, to run inside `box.sh`: install 59 from its mirrored tree into a made-up entry folder; install 60 from its mirrored tree over it; check the action `installed`, `entry.json` = 60, `boot.prev.mjs` = 59, `verify` empty, `self-test` of 60 passes; then let a 59 `boot.mjs` with a made-up daemon see the higher number and exit 75.

## The same for the mesh: 42 with old content
If mesh 41 fails, the way back is a mesh with a higher number, **42**, and the content of the one installed before. The number stands in two places that must agree: `export const meshGateVersionV1` in `🧷️sidecars/🕸️mesh/🟨️.mjs` and `gateVersion` in its `🧬️schema/🔣️.json`; fixtures and a test (`🔢️gate-version.json`, `🔢️gate-text`) repeat it and go red otherwise. Today's installed content differs by machine (39 on most workers, 40 on the hub, saved in `mesh-40-original`), so the main session has to say which one. A healer that still holds 39 in memory installs 42 by itself; `trial-mesh.mjs` covers exactly that for a repaired 42 made from 41, **not** for 42 with old content, and it was not run by me. A dead gate receives 42 only by replication, so it needs a running daemon or a person. 41 also changes companions and the healer, so 42 must say for each whether it stays. No stage for 42 was made.

## Mesh 42 with old content: for an emergency only

Decided by the main session on 27 December: the content of live's 39 as it is in the repo (not the older text with the same number that takes turns with it on most workers), with the number 42. Not made yet. What comes back with it:

- **The clean-up deletes unknown folders below `.cache` again** (below 24 GiB free after 30 minutes without a write, below 28 GiB after 7 days). Work set aside there is in danger; save it before landing 42.
- **The sweep that does not ask for the content of what it removes** comes back.
- Everything else 41 repairs is gone again; its list is in `mesh-41.md`.
