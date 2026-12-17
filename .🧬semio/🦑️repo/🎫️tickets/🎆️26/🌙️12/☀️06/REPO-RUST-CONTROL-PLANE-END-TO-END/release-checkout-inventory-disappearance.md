# Release checkout inventory disappearance

The fresh release preparation in `20261217T031247768Z-77772-zgkanq` stopped while reading metadata for the dot-temporary checkout entry `✏️s/🔌️plugins/🏭️process/📦️packages/🟦️typescript/.8c4676064e4`. Its system error was `ENOENT` from `lstat`, reported by `readHealingV1` during the snapshot inventory. The temporary name had been listed and disappeared before the walker reached it.

Each churn-tolerant inventory now uses the existing bounded `snapshot` retry policy. A classified edit drains the outstanding walk batch and causes a fresh complete inventory, including root recomputation when the caller provides a root function. The successful walk alone supplies the roster for staged-output reconciliation and consumption. Earlier file values remain reusable when their stamps match. Permanent or exhausted faults still propagate.

Portable fixtures remove a dotfile immediately after it is listed on the first inventory or the confirmation inventory. Both capture the surviving dotfile, compare the complete contents with an independent Python filesystem traversal, and check that a failed inventory does not reach the reconciliation callback or cause rereads of untouched files.

| Evidence | Repo run |
| --- | --- |
| Exact release preparation failed on the disappearing entry | `20261217T031247768Z-77772-zgkanq` |
| Focused Bun proof passed both controlled races and all 18 checks | `20261217T032039964Z-87573-c99xfr` |

The release preparation itself remains unrerun. The focused run was already terminal when new execution was paused for host memory pressure.
