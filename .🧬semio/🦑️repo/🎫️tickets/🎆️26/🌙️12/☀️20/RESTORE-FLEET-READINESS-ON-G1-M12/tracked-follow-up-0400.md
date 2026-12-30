# 04:00 UTC tracked-file custody

The read-only status comparison checked 10,063 tracked status paths against the earlier receipts and the 03:31 tracked-delta capture. It found 7,986 with identical metadata, 35 with different or newly observed regular-file metadata, 2,042 absent paths and no non-regular paths. Untracked and ignored paths and the wider source-first archive were outside this comparison. The index was opened through Git's no-optional-locks status route.

All 35 selected files were cloned into `~/.local/share/semio/replica-recovery/g1-m12-20261227-tracked-follow-up-0400`. The capture read 5,528,558 source bytes, checked per-file stability and matched each source SHA-256 to its clone without a capture error. A separate read of the completed custody set independently rehashed and verified all 35 clones. Earlier custody sets and the live files remain in place. These are same-volume copies made at different times.

| Check | Run |
| --- | --- |
| Bounded status and metadata comparison | `20261227T040016144Z-50493-f0364j` |
| Protected clone and source-and-clone comparison | `20261227T040059083Z-56326-cog591` |
| Independent reread of the protected set | `20261227T040106607Z-57261-wihrj2` |
