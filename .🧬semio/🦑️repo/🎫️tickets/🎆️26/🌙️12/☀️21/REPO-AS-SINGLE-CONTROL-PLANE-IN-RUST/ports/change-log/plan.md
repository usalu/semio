# Change log: one local record of what moved in a checkout

Consumers: persistent snapshot (a4e16), tree index (a45311), dashboard. Pull only. Not tied to the replica daemon. Build after turn 5.

## Why the operating system history alone is not enough (measured, macOS, this machine under load)

FSEvents history replay of the checkout from a cursor taken N seconds before:

| Cursor age | Replay | Events | Subtrees to rescan (history dropped) |
|---|---|---|---|
| 0 s | 42 ms | 0 | 0 |
| 11 s | 0.6 s | 1,153 | 0 |
| 62 s | 1.8 s | 7,045 | 0 |
| 187 s | 6.7 s | 46,927 | 185 |
| 428 s | 7.5 s | 149,834 | 1,186 |

Replay costs grow with the age of the cursor, and after three minutes it loses events. A stat walk costs 3.4 to 4.5 s. So replay only pays for cursors younger than about one minute. The git fsmonitor feed answers in 2 to 600 ms but forgets after about 300 s once it has another reader.

## Base

Extend `🧰️framework/🔨️modules/📁️filesystem/👀️folder-watch/📜️history`. It already has the contract `cursor(root, folder)` / `replay(root, since, barrier, patience) -> {changes: [{path, folder, appeared, rescan}], everything}`, a file journal with lease and writer, and a recorder for Linux. No new contract, no second watcher.

## Design

- **Recorder**: one small process per checkout (`repo` worker argument), started on demand by a reader, singleton by lease, exits after one hour without a reader ("work is going on"). Backends: FSEvents live stream (macOS), `ReadDirectoryChangesW` (Windows), inotify (Linux, exists). The file journal becomes the primary source on all three; FSEvents replay and USN remain as bridge for a young cursor when no recorder ran.
- **Loss**: "must scan subdirectories" writes `s <folder>`; a drop without a folder, or a root move, writes `!` (= everything). The reader never receives a silent gap.
- **Cursor**: (log identity, byte position). Foreign identity, truncated or rotated past = `everything`.
- **Barrier**: the reader writes a marker and waits for it in the log, bounded by its patience. No live lease = "cannot answer" at once.
- **Volume**: today one journal is 4 MiB; at the measured rate (median 1,300 paths in 10 s) that is minutes. Needed: append-only segments with a total cap (64 MiB), one row per path per flush window, and below build output, `node_modules`, `.cache` and `.git` one row per folder per window. The tree index relists the containing folder, so folder rows are enough for it; nothing is left unrecorded.
- **Ignore files** are reported like any file (they force the tree index to walk). The log folder never logs itself.
- **Cross-platform / multi-user**: all state in `<checkout>/.cache/f/changes/`, no registration, no privileges.

## Consumers

- **Snapshot**: `state.feed` holds the log cursor; `everything` or "cannot answer" = stat walk. Replaces the git fsmonitor feed (`📡️feed`), which is deleted.
- **Tree index**: cursor in its listing; `rescan`/`everything` as above; same function it calls today.
- **Dashboard**: pulls with its own cursor; a pull counts as a reader and keeps the recorder alive.

## Order

1. Interim for the snapshot (only until step 3): while a command ran within the last hour, one reader asks the git feed once a minute and appends the named paths and the new token beside the base. A token alone must not be renewed, the paths would be lost. Idle machine: nothing runs, the next command walks (4 s).
2. History contract: segments, coalescing, `!`/`s` cases as shared fixtures (`🧪️tests`, existing Python oracle plus `watchdog` as third-party check).
3. Recorder for macOS and Windows, on-demand start, lease; snapshot switches to the log; interim and `📡️feed` removed.
4. Tree index and dashboard switch.

## Open

- The recorder's cost under a full build (CPU, events per second) is not measured.
- Windows backends are untested on this machine.
- The replica watcher (`👁️watcher`) keeps its own FSEvents backend; folding it into this log is a later step for its owner.
