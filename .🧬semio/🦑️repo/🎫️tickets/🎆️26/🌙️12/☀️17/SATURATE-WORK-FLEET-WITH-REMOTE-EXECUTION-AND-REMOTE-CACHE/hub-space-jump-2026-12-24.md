# 📈️ Hub free space jumped by 95 GiB on 2026-12-24 (read-only look)

## What is measured

- The hub's metrics (`host.disk.free`, 10 s steps): 35.6–45.6 GiB, then 06:04:10 45.6, 06:04:20 83.6, 06:04:30 94.9, 06:04:40 131.0 GiB (local time). The whole gain took about 30 seconds.
- Between 04:30 and 06:00 the figure only drifted (42 to 36 GiB), so nothing was freed slowly.
- File count went **up** between the two readings (inodes used 53.4 M after the overlay removal, 54.8 M at 06:35): this was not a removal of many small files net.

## What did not lose anything

- Content store snapshots: all origins present, 130 files (122 the evening before). No `v1/reclaim.json`.
- `~/.ff`, `.ffab`, `.ffbase`, `.ffm`, `.sv`, `.sx`, `.bgm`: present. Save folders: present (checked by the coordinator, with a sample of 2,284 store contents).
- Agent transcripts, 05:02–05:05 UTC (06:02–06:05 local): reads, a bundle build, messages. No deleting command in that window.
- No folder under the home, `/Applications`, `/Users/Shared` or the user temporary folder (4 levels deep) changed its entry list between 06:03:55 and 06:05 apart from Chrome and system service folders.
- System log, 06:03:55–06:04:45: no disk image detach, no unmount, no CacheDelete or purge run, no local snapshot (the volume has none).

## What happened at that moment

- A person was using the hub: RustDesk was connected, Google Chrome was started at 06:04:02, AnyConnect and Shortcuts services were active.

## Conclusion

**The cause is not identified.** Nothing points to an order of ours or to a loss of ours. Two explanations fit a gain this large and fast without a folder changing, and neither is proven: a process letting go of large files that had already been deleted (their space only counts when the last handle closes), or macOS releasing purgeable space. A deletion by the person at the machine outside the folders looked at (`/Library`, `/private/var` outside the temporary folder) is also possible: ask them.

## So that the next one can be named

The metrics keep free space but not where it is. A record, at every step of more than 5 GiB, of the processes holding deleted files (`lsof +L1`) and of the sizes of the mounted images would have answered this. Not built.
