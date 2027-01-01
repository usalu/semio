# 3D surface picking while the triangle index builds

The browser import suite exposed an incomplete cross-file change. The working-plane caller and existing surface test expected the sliced index to publish its root bounds early. The shared implementation lacked the root result and the ray-bounds export. The peer comparison showed the same implementation bytes and an older caller. The repair preserves the current caller and finishes the intended bounded behavior locally.

The index now accumulates the complete outer bounds through its existing triangle slices. It publishes only a finite box after all triangles contribute and before the hierarchy finishes. The working plane can exclude rays outside the box without scanning the mesh while the index is pending. The same slab routine handles the early box and hierarchy pruning. An index retired during buildup clears its root. The local-ray fast path also checks the affine bottom row before inversion so a projective result goes through the caller's existing fallback.

The current-source browser suite passed all 114 tests in 20270101T104851779Z-29012-ig3tap. The focused surface suite passed four tests after the affine guard in 20270101T104934448Z-29803-vtnc5y. It independently checks Three.js ray and box intersections, pruning without vertex reads while the hierarchy is pending, and nonuniform or reflected instance transforms. The installed Pages artifact was left intact.

The independent root-box test now replays five neutral JSON ray cases, including exact equality at the traversal limit. The current fixture passed with the full surface selection in 20270101T105032318Z-30775-yvkbxp.
