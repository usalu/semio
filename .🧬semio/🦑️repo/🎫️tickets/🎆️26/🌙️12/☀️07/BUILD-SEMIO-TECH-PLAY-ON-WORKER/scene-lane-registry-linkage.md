# Scene Lane Registry Linkage

The immutable Play cut `22389` failed at plugin registry generate because `sceneOverlayLaneWire` was absent from the scene lane exports. Current live `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🟦️.ts` has SHA-256 `0d43666877bfb3e29afa79bf9df62b91152c8958410967ca49cda30b804e7c16` and explicitly re-exports `sceneOverlayLaneWire` on line 4. The lane-contract owner has SHA-256 `69f1323a1e5be1cf0962601e678c09c8b9f1833926e0a826522d10810946de53` and defines the function.

Managed live Bun import of the exact registry `📇️registry/📜️script.ts` and a runtime function check for the lane export passed in run `20261213T213734012Z-86749-r8rrgj`. This is a linkage proof; it did not generate registry artifacts or rebuild the immutable cut. No source was changed in this audit. A future release capture must include the verified current lane bytes.
