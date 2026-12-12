# Fixed-buffer wall joins and mounted IFC retry

## Stage and test evidence

The combined `qe` candidate preserves qb's baseline and both House input pins. It includes the mounted artifact retry guard from qc and fixed-size wall-join kernels from qd. Descriptor SHA-256 `4b1f0ff4b8734040c5c2cc0d845e6fcd412f11c24d187421f37b1420b8dbed89`, patch SHA-256 `45bc00ab48abcc42cc86bb751e504d464a06c685657f448b9c526a47763e5df7`. The stage's own reader rechecked all 28 entries and both pins, and Tree-sitter parsed the 26 Rust postimages in `20261211T021250348Z-68129-tqe2pu`. Read-only apply-check passed `20261211T021250345Z-68131-cmiu6x`. Exact disjoint merge from qb/qc/qd used `bim-combine-disjoint-stages.ts` in `20261211T021202731Z-67493-611lbb`. No overlay, product compiler or acceptance launch ran.

## Wall join geometry

The actual wall join kernel now finds its clockwise and counterclockwise neighbours using one pass, constant storage and the existing total-angle, key and tip order. It retains the wrap case and signed-zero order. SQLite's independently ordered rows matched the scalar model for 1,332 current-tip cases, including wrapped, tied and signed-zero angles, in `20261211T021327309Z-68693-xfnyrb`.

Triangle pair clipping now uses two fixed nine-point buffers. A half-plane pass can output at most floor(3n/2) vertices, even with repeated boundary points, so starting with three points requires at most nine after three passes. The independent Python model agreed with Shapely on 1,003 triangle pairs, including coincident, overlapping and tangent fixtures, in `20261211T021215027Z-67664-uk9wi5`. The staged Rust tests also compare angular neighbours to the previous sorting rule and check the three exact clipping outcomes. Those Rust tests remain uncompiled. The wider join still needs funded selection of contact arms and streamed triangulation for curved band overlaps, then downstream layout, attachment and mounted consumption. The current kernels alone do not enable cold House BCF.

## Mounted retirement and provenance

The qc retry guard rejects a second work turn that follows failed serialization while the finished IFC artifact is still owned. It prevents re-entry into the already exhausted writer and preserves custody for close. The issued-read omission fixture now retries and checks deterministic refusal and unchanged retained progress. Independent release accounting and the public arbitrary-model serializer are still open. See `ifc-artifact-retry-stage-0211.md`.

The reviewed browser source gate establishes qb's product sources, its two House inputs and the separate geometry kernel plus test mirror. The post-build gate requires the exact geometry producer in real WASI compiler provenance. Thirty-one focused tests passed and the historical geometry in 5f47 was correctly rejected. No corrected compiled publication or wired positive producer callback was observed. See `browser-qb-geometry-provenance-0211.md`.

The verifier now also recognizes qe as its own reviewed contract with the same two House and two external geometry pins, without changing qb. The focused source-gate tests passed 5 tests and 62 assertions (`20261211T021351585Z-69006-00kted`); the retained 5f47 cut again refused before callback. See `browser-qe-reviewed-gate-0213.md`.

## Source custody and replica

The exact frontend source 15c6 was renewed through approximately 03:42:15 UTC by replacement holder PID 67677, managed session 81902. Its predecessor reported release and exited zero only after held overlap. The new holder was confirmed live in `20261211T021250336Z-68130-qt1vhi`. The same receipt still showed the coordinator-managed replica in `recovering/apply` for `7ea0be8606a6…`. The current qb preimage and pin recheck saw no drift, and qe reverified them after authoring. No new authenticated remote build route was established and the local memory Warden remained in warning.
