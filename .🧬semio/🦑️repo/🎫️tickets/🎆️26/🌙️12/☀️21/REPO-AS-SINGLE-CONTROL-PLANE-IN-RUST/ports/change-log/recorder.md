# Recorder (step 2): the change log without the git feed, on macOS and Windows

Code after turn 5. Linux keeps the inotify recorder of `folder-watch/📜️history` and writes the same lines.

## Process

- One per checkout: the recorder holds the OS lock on `.cache/f/changes/owner` for its whole life (as step 1).
- Started by a reader that finds the lock free. Ends after one hour without a reader, when stopped, or when the checkout is gone or moved.
- Watches before it writes the header, so no change falls between the two.
- Every start is a new log: what happened while nothing watched is unknown, so older cursors answer `everything`.
- Header `{"log": id, "root": canonical checkout path}`. A reader whose canonical checkout differs gets "cannot answer" and starts a recorder.

## Backends

| | macOS | Windows |
|---|---|---|
| API | FSEvents stream, `FileEvents`, `NoDefer`, `WatchRoot` | `ReadDirectoryChangesW`, whole subtree, file, folder, size, write time, attribute filters |
| Overflow of one folder | `MustScanSubDirs` (also with `UserDropped`/`KernelDropped`): rescan that folder | none |
| Overflow of everything | that flag on the root, `EventIdsWrapped` | zero bytes returned or `ERROR_NOTIFY_ENUM_DIR` |
| Root moved or gone | `RootChanged` | the handle follows a moved folder: each beat compares the file id at the path with the held one |
| Mount below the root | `Mount`/`Unmount`: rescan that folder | a reparse point is not followed: its own row only |

The stream and handle code of the replica watcher (`👁️watcher`) is the starting point, but it reduces every loss to one `Overflow`; the recorder keeps the folder.

## Lines

A row says "look at this path again", never what happened. So rename, delete, and delete then create under the same name need no pairing and do not depend on event order: the reader compares with the disk. A folder that appeared, vanished or was renamed is a row with `rescan: true`, for the old and the new name.

Notifications are collected for 50 ms, made unique, written as one append, closed by a `token` line (`r:<sequence>`). Lines after the last `token` line do not count.

## Reader

`replay` writes a marker file `.cache/f/changes/barrier.<name>` and waits, at most its patience, for `{"barrier": name}` followed by a `token` line. Everything that happened before the marker precedes it in the log. No answer in time, or a free owner lock, means "cannot answer": never a partial answer.

## Sleep and clock

Whether notifications survive sleep is not verified on either system, so the recorder does not rely on it: when the wall clock advances more than 30 s beyond the monotonic clock between two beats, it writes `everything`. A false alarm costs one walk.

## Size

Segments `log.<first position>.jsonl` of 8 MiB, at most 8. A position is the byte offset in the log as a whole. A cursor before the oldest segment answers `everything`. Below build output, `node_modules`, `.cache` and `.git` one row per folder per batch.

## Tests (`🧪️tests/🎙️recorder.json`, schema `🧬️schema/🎙️recorder.json`)

- `translate`: neutral notifications to log rows. Each backend maps its flags to these notifications; rename, same name again, overflow, sleep and moved checkout are cases. Runs on every system without a watcher.
- `scenarios`: real operations on a folder. The answer must cover every path that differs between the listing before and after (itself or a rescanned folder above it), or say `everything`. Runs against the real recorder; `watchdog` (Python) is the third-party watcher run on the same operations.

## Open

- Sleep behaviour and the recorder's cost under a full build are unmeasured.
- Windows has no machine here: the Windows cases are untested until one runs them.
- Bridging a restart with the OS history (FSEvents event id, USN) for young cursors is left out.
