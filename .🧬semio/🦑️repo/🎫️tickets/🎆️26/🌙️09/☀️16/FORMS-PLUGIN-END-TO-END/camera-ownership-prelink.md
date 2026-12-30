# Camera ownership prelink

Prelink 20261227T092139443Z-46306-kg9pbk found duplicate setWorldCameraOwned exports. The live worldCameraOwned reader treats both a WeakSet transition claim and the file-camera userData flag as ownership; the real rig sets and removes the latter independently. Removed the duplicate setter that wrote the file-camera flag, retaining the transition WeakSet setter and both reader inputs.

A ticket-local test using real three.js cameras failed before the edit because the duplicate setter cleared an independently held file-camera flag (20261227T092439548Z-52411-1w3jzl) and passed afterward (20261227T092450927Z-52824-4jg5hd). Bun transpiled the file with exactly one export (20261227T092516925Z-53660-g4auv5). The existing clip-plane suite produced 2 pass/2 fail (20261227T092504716Z-53251-t5vsrp): its near-plane expected values target an older formula and its ownership assertion ignores the file-camera flag used by the current rig. Those separate disagreements were not changed. Full browser prelink remains pending.


## Follow-up contract audit

The current near-plane source documents a fixed 0.2 CAD near plane at normal distances and a 1/20 distance reduction at close range. A three.js frustum check at distances 0.11, 1, 4, 100 and 100000 confirms the origin remains visible and a point inside the near plane is clipped (20261227T093243681Z-71917-s3jch3). It also confirms NaN input currently yields NaN, whereas the older suite expects a finite 0.01 fallback. Projection checks validate finite cases, not the intended non-finite fallback or quantized-vs-fixed policy.

Ownership has conflicting authored tests: r3f/🧪️tests/📏️clip-planes expects userData to be ignored and the transition setter not to mutate it; camera-view/📏️clip-planes/🧪️tests expects the setter to write the userData flag (fails at 20261227T093223424Z-71235-1x0t6e). The live rig independently sets and deletes that flag, and the current reader recognizes both it and the WeakSet. The ticket-local overlapping-owner test preserves both claims. These sources do not establish which test contract should be retired or what non-finite near policy should be; no additional production or test edits were made in this follow-up.
