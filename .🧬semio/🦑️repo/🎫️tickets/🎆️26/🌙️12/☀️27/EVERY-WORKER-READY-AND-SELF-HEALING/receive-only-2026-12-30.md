# 🔇️ Six machines that only receive, 30 December 2026, 05:55

> **30 December, 06:35: no machine is copied completely in the strict sense.** Left out are files over 1 MB, ticket folders, folders unchanged for 14 days and edits of equal size older than 72 hours; the newest edits may have gaps too (`young-copy.py`), `slow-copy.py` makes them again. The full looks stand. No reset, restart or healer change rests on a copy named here alone.

## What the seal is
**Measured:** all six run the sync program `e13d499a`. So do m03, m07, m08, m10, m14, m15, m18 and m21, which send. Its seal is in the store since 21 December, 06:32 (`v1/bootstrap/code/e13d499a…/sealed.json`). The seal is not missing.

**Read in the source, inferred for the running program:** the program asks the store for its seal once, when it starts. A store that does not answer at that moment counts as "no seal", and it then only receives until it is started again. The newer source looks again regularly (`SealRecheck`, `🏃️daemon/🦀️.rs` 106 to 126). The running program does not: its binary holds neither that setting nor the text `daemon.sealed`. The program on m16 (`48ceffa6`) has it.

**It is not one of the user's switches.** The four holds do not name it. But the cure needs the user's yes:
- **A restart** would most likely end it at once. Then the machine sends its old work, and this program puts it over newer texts of others. A healer, a crash or a reboot can cause such a restart at any time.
- **The new sync program** looks again by itself. It is a native binary, so the hold applies.

## Table
| Machine | Reason | Unsent files | of these: missing on live | other text on live | in ticket folders | Who can end it |
|---|---|---|---|---|---|---|
| m06 | seal not read at start | 6,106 | 1,533 | 401 | 4,172 | user |
| m11 | same | 5,390 | 4,644 | 672 | 74 | user |
| m02 | same | 3,232 | 1,763 | 1,240 | 229 | user |
| m17 | same | 1,545 | 871 | 646 | 28 | user |
| m20 | same | 1,000 | 669 | 314 | 17 | user |
| m22 | same | 331 | 107 | 217 | 7 | user |
| Sum | | 17,604 | 9,587 | 3,490 | 4,527 | |

**How counted:** the lists `mXX.judged.json` of change-sets (29 December, 13:41 to 14:32) without texts that are older versions or already in live, then compared with live by checksum at 05:50. **Checked on 30 December, 06:45:** the scripts behind these lists ask again for whatever a machine leaves out, so the field `rest` makes the number no smaller (read in the scripts, not measured). **Not in it:** files over 1 MB: m11 549, m17 527, m20 463, m22 20, together 1,559 files or 11 GB, not judged whether own work; m02 and m06 not counted. Also not in it: what people wrote since the lists. "Missing on live" can include files somebody deleted on purpose. The texts in the lists are saved on the hub; files above 1 MB are not.

## Order that keeps everything
1. Bring the unsent work to live per machine, or have its author decide (change-sets has the stages `mXX-bring-…`). m22 is the smallest.
2. Fresh list on that machine; it must show nothing left that would go over a newer text.
3. Only then the user's yes for one restart, first on m22.
