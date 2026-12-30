# Old snapshots in the hub's store: may they go?

28 December 2026, 20:45. Read and calculated only; nothing was removed.

## Answer

Yes, by what I could check: 150 of the 159 snapshots can go, which frees 48.8 GB. Nine stay (3.2 GB). No machine needs an older one, and nothing in contents or journals is touched.

## (1) Who could still need an older one? Nobody

Every place in the code, script and native, takes the newest snapshot. The native reader takes the next older one only when the newest cannot be read; that is why more than one should stay.

Compared with the newest snapshot (28 December, 04:56) by the positions the machines report:

| Machine | Behind the newest snapshot | Needs a journal part that is gone |
|---|---|---|
| m04 (last heard 24 December), m05 | in 15 journals | no |
| m13 (last heard 25 December) | in 13 | no |
| m12 | in 11 | no |
| m19 (retired, last heard 8 December) | in 21 | yes, already today; it would start from the newest snapshot |
| m09 (never enrolled) | reports nothing | it would start from the newest snapshot |
| all others | in none | no |

The journals are unbroken since 13 December. So the machines that are behind simply read on; they need no snapshot at all.

## (2) Does the newest one give the same state? Yes

Tried with the hardest pair (`snapshot-pair.py`): the oldest snapshot (13 December) plus all 862,424 journal rows up to the newest one, compared path by path with the newest one.

- 1,422,568 of 1,422,570 paths are equal in clock and content.
- The other two have the same content and only another clock; both are ticket scripts of 11 December.
- No path is missing on either side.

## (3) Proposal: which stay

- the newest three
- the newest one of each of the last seven days

That is 9 files, 3.2 GB. The other 150 (48.8 GB) go. New ones keep coming, 5 to 17 a day at about 360 MB, so the same rule would have to run again; today only the compaction does that.

## Before removing

- Only files in `v1/snapshots/<machine>/`, named one by one in a list made right before. Not the journals, contents or `._*` files in `deletes`.
- Not while a machine is just reading an older one: none should, by (1), but the files opened on the hub can be checked first.
- Not with the compaction: that would also remove journals and contents.

## Not checked

- The installed programs may differ from the source I read.
- Whether people use old snapshots to look something up. `deletion-query` takes the newest one.

## Found on the way, for the question about the compaction

g1-m03, m07, m11, m18, m21 and m22 report `sync: false` at the moment. The rule for removing journal parts does not wait for such machines. So the compaction could remove parts they have not read.
