# The waiting locks: plan for the night of 1 to 2 January 2027

Word of the coordinating session, 1 January, 06:20: a lock counts as free when no Mac with a RUNNING sync holds it; otherwise the rule of 02:55 stands unchanged.

**State 06:24:** 171 ready, **161 free**, 10 wait (g1-m10 7, g1-m20 1, and the two of trinity that eight Macs hold). Sync off: see the program. The Macs' answers behind it are of 03:00.

## Before the first group

1. Lock watcher's offers fresh; `free-locks.py` with new answers of all Macs (about 7 minutes, hub calm), or `count-waiting-locks.py` over saved ones, then `locks-free-while-some-rest.py`.
2. The sync of g1-m02, m08, m11, m12 and m22 still off. If one is on again, its locks wait.
3. Every own lock of these Macs secured by sum; those not secured are named and stay out.
4. Cargo accepts a sample of each group with --locked: the lock that lands, over live as it is then.
5. `exposed-before-a-landing.py` for each group, in its minute.

6. **New since 06:57 (change-sets, and seen for real on g1-m17 at 06:58:08):** g1-m06, m17 and m20 receive but do not send, and there an arriving file REPLACES an own one whole; the same on g1-m03 once its sync is on. So a lock of which one of these Macs has an own text waits, whatever is in it, until its author knows. Asked anew for all 161 in one call of `exposed-before-a-landing.py` in the evening, not from the answers of 03:00. Of the six locks landed at 03:05 none of these Macs had an own text.

## Landing

Groups of 10 from 23:30, or at midday when the hub stands below 30; not in working hours. None while g1-m15, m18 or m21 publishes slower than 120 s or has 200 files waiting (land-few-locks.py checks it). First those that close a workspace somebody needs today, by name.

## Afterwards

Every landed lock goes onto the protection list with the resting Macs that have an own one (`protect` in the program's file): before one of them is switched on, its lock is joined with live's, since its manifests ask for more.
