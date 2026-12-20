# Stored Fallback Rescue Directory Ownership

The fallback copied packages from the download cache into a fresh `semio-rescue-*` directory each time it needed a package rescue. It passed the directory as `NODE_PATH` and previously left the directory behind after the stored child settled or a copy failed.

Each default rescue now carries a release function for its own staging directory. A failed copy releases the partially populated tree. The fallback awaits the stored child's close before releasing the tree, and the signal listeners remain active through that close. The release function verifies the device and inode of its staging directory. An injected rescue path stays under its caller's ownership.

The coordinator's read-only snapshot found 360 matching directories in the temporary root used by the pinned Python. The directory modification times ranged from December 16 at 22:34 UTC to December 17 at 01:27 UTC. Five bounded samples were 156 KiB each. Those directories document historical allocations. This patch performs cleanup only for directories it creates.

## Verification

- Before the change, four regressions reproduced leaked directories after a successful child, a rejected child, a partial copy, and a real child's nonzero exit. The borrowed path test already passed. A separate regression reproduced deletion of an unrelated replacement before the identity check was added.
- The fallback suite passed all 17 tests through the sealed `repo tools exec --light bun -- test` gate. JSON vectors record the expected ownership outcomes and Python `os.path.isdir` independently observes physical directory presence. The real subprocess tests cover nonzero exit and forwarded termination, including package availability through the child's signal handler and removal of the forwarding listener. The termination case runs on POSIX.
- The adjacent sealed tests passed all 34 tests through the same gate.
