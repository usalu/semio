# Bone texture updates for edited glTF skins

The mounted stage now asks Three.js to rebuild and upload its bone texture when at least one joint matrix changes. Camera movement and changes to a mesh's own transform reuse the current texture. A mesh transform still updates its inverse bind transform, surface bounds and picking. Joint edits continue to use Three.js to build the actual GPU texture, and context recovery builds a fresh stage-owned skeleton.

The Chromium WebGL2 harness first reproduced three bone texture updates on three camera-only redraws. After the change, it intercepted real texture submissions and observed zero bone data uploads for the same camera redraws, zero for two mesh-transform redraws, one after editing the joint at a fixed playhead, and zero on the repeated draw. The edited raster moved by the expected 29 pixels. Earlier in the same run it checked byte-identical layered skin rendering across context loss and restoration, and reported zero draw and release errors. The test is [skin-stage-recovery-browser-check.ts](skin-stage-recovery-browser-check.ts).

The language-neutral fixture also checks the texture version through camera, mesh-transform, joint-edit and redraw cases. An independent Three.js skeleton verifies the bone matrices after each operation. The transport, pose, stage and raycast suite passed 51 tests. The mounted timeline and viewport run passed 31.

The full packaged browser run and Pages staging remain queued. Local memory pressure and the lack of an eligible fleet runner still gate the release.
