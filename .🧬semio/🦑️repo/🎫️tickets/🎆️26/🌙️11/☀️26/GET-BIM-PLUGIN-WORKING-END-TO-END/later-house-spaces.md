# Later House Space Sources

After basement space #3243, the Hall occurrence is #3251. Its source seed is (3,3), and its four wall-derived corners form IFC polyline #3246; its extrusion #3248 has clear height 2.5. Covering requirements #3252–3256 follow the occurrence before the next space. The House source has no curtain walls.

The same-storey hanging ceilings on the ground and upper levels are disjoint from the seeds of g1, g2, g3, u1 and u2. The staged disjoint-ceiling space-cover donor tests one arc-aware boundary segment per paid turn and rejects any ceiling whose bounds could contain the seed. The independent `verify-disjoint-space-cover.mjs` check matches those five extrusion depths in both retained IFC captures; it does not execute the Rust donor.

`verify-later-rectangular-spaces.mjs` derives the lower-left rectangles for g1, g2 and u2 from authored wall axes and layers and matches both captures. Existing scoped wall-face selection is reusable for those after real joined-shape verification. G3 is rectangular but its captured ring starts at upper-left, and u1 is six-vertex L-shaped, so a fixed lower-left rectangle emitter must not be used indiscriminately for later spaces.

## Same-storey arrangement reuse

`🗑️generated/ifc-original-same-storey-room.rs` stages a selector that immutably borrows one completed `OriginalCurvedRoom` and proves the next bounded source seed has the same storey before scanning that existing Boolean path. The companion accessor splice exposes only the source-authenticated completed path and extent. The borrow prevents retirement or mutation of the original while selected; the caller must keep it in a separate stable owner. The new selector is parsed only and has not run in a funded fixture.
