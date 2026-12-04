# Input proof image compaction

The private case-sensitive APFS image backing `/Volumes/semio-input-proof` was normally detached, compacted offline and reattached on December 4 after the public installer exited successfully, the 33-case snapshot-lane suite finished and each other reader confirmed release. The installer owner first retired its exact remaining private warden. `lsof -nP +f --` reported no holders immediately before detach, and the mount inventory showed no nested mount. No force or process signals were used by the compaction driver.

| Physical measurement | Before | After |
| --- | ---: | ---: |
| Sparse image allocated bytes | 12,576,669,696 | 8,549,076,992 |
| Host filesystem free bytes | 10,497,036,288 | 14,484,635,648 |

The image released 4,027,592,704 allocated bytes. The parent filesystem independently gained 3,987,599,360 bytes while other host activity continued. The filesystem UUID `2E5920B0-36CA-4994-B7C8-4FDBFC22FB28`, image device/inode, disabled ownership and SHA-256 witnesses for both existing private profiles and the lock-verified test dependency receipt matched after remount. All readers were notified that the original mount point was available.

[Verification driver](compact-input-proof.py) · [Raw compaction output](🗑️generated/routes/input-proof-offline-compaction.log)
