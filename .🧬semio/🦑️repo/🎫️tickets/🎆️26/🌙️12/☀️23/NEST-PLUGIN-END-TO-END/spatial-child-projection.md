# Child mesh projection allocation

`bodies_in_with` previously cloned each resolved child mesh position array on every scene projection, before bounds calculation. It now borrows the child positions with `Cow<[f64]>` for the duration of projection; generated meshes continue to own their positions. This avoids an allocation and an O(vertex count) copy per resolved child kind per projection. Bounds, rotations, row order, scene identities, picks and child resolution are unchanged; no cache invalidation or persistent data change is introduced.

The language-neutral `child-projection.json` covers identity and 180-degree bounds. The ticket check independently computes bounds through SQLite and checks the child branch borrows while inline generated data remains owned. Both pass; scene and test parse-only checks pass. The native fixture unit test has not run because the fleet build is queued. No measured latency claim is made.
