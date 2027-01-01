# Native IFC coplanar split preview

The neutral IFC4.3 fixture replaces one side of the proved oblique solid with three separately authored coplanar AdvancedFaces. The split uses native edge, bound and plane references and keeps the original closed volume. R388 rejects the valid split with `ifc.brep.planar-convex.non-convex-shell`. The unmodified source regression reproduced that refusal in `20270101T073244636Z-83550-5lyhnx`.

The R389 candidate preserves exact source-decimal face and support-plane tests. It admits a vertex on the support plane of another face, then requires the triangulated solid to pass the repository's existing manifold, winding and intersection checks on normalized coordinates. The additional validation has bounded work, progress callbacks and cancellation. The three facets keep their individual IFC IDs in the mesh, and a split point outside the convex shell is rejected.

Seven native cases and 15 assertions passed across the new coplanar and retained distinct-item cases in `20270101T073422810Z-93824-60umsy`. Strict TypeScript passed the one-file overlay and ordinary application entries in `20270101T073422804Z-93825-gsg985`. IfcOpenShell 0.8.4 independently validated the IFC4X3_ADD2 fixture with zero EXPRESS violations, five source vertices, six triangles and volume 32. Receipt `20270101T073446275Z-96222-mjpe36`.

The matching builds contain ten assets totaling 7,071,360 bytes. Manifest `2334de13629c365e798c3e9ce6ae9eeda745b489c1f733b6ebbf3e2a8102394c`, build receipt `20270101T073446158Z-96223-wsr8xp`, authentication `20270101T073648006Z-15247-9smriu`. The one-file plan is `b3cbf23aec87cdf679b8dddf5e0138e23e37a6d4165709963441cb0638eeaec4`. Focused native, Chromium and WebKit qualification is under receipt `20270101T073723576Z-17263-sqb6dz`.

The focused qualification finished with 11 cases and 49 assertions across native, Chromium and WebKit in `20270101T073723576Z-17263-sqb6dz`. The ordinary installed source reproduced the exact package, and physical Chromium passed two cases and 18 assertions for coplanar solids and PnIndex textures. The complete staging receipt is `20270101T073851792Z-21778-wrbl6q`. Source receipt `54f0f03248553f2ec3d14baa6208eee844326f13439592ea396f2e7e3f046ef6`, Pages receipt `8eff072ff6ce4da47313ec542b20b83e5ccc05e0a8e74c4fe87da9734125ba0a`.

Nine additional physical Chromium cases and 80 assertions passed for service-worker history, local draft restore under confirmed loss of connectivity, explicit language behavior, exact release repair and IFC4/IFC2X3 keyboard focus. The same receipt verifies all ten physical assets before and after the tests. `20270101T074004855Z-23784-0owx83`.

Stock Firefox 162.0.1 passed native opening edits, updated canvas, and exact IFC export with a verified isolated BiDi profile. WebKit passed the physical coplanar preview in both geometry routes and exported the exact STEP file. Physical asset checks bracketed both runs. Receipt `20270101T074052035Z-26127-njpvxh`.
