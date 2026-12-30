# Retained lost-content delta custody

At 03:28 UTC the current `.cache/f/lost` tree was compared by path, device, inode, size, mtime and ctime with the earlier `g1-m12-20261227-git` custody manifest. One new or metadata-changed regular entry was found: `.cache/f/lost/1798341693225-info-exclude`, 541 bytes. It was separately APFS-cloned to `/Users/ueli/.local/share/semio/replica-recovery/g1-m12-20261227-lost-delta-0328`; the clone and stable source both had SHA-256 `321dffcb77a68a6c079d35da12944866b895b4cc9fb3b1fae72fe9468c7eafeb`. No scan or capture errors were reported.

This compares filesystem metadata to an earlier point in time and cannot rule out unobserved changes or later arrivals. The capture is on the same volume and is not an independent backup. The earlier lost-content custody remains intact.
