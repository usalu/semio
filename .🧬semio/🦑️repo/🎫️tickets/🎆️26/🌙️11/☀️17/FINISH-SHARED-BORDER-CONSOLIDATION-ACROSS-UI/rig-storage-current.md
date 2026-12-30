# Renderer type and rig projection contracts

The storage-limit labels now include the stored-file action, partial-download notice and failure notice in English and German. The shared rig animation marker accepts the already parsed `RigLane | null`, matching its only production caller and the existing rig tests, and therefore does not parse the lane again.

The rig stage now calls the existing shared `applyRigFrustum` projection helper. Three.js `makePerspective` produces NaNs for an infinite far plane; the helper supplies the glTF limit while retaining finite and orthographic behavior. The existing camera fixture compares this projection to an independent analytical matrix and verifies far visibility, inverse, and restoration; the rig tests also compare playback and pose against Three.js.

Verification: seven Bun storage tests, eight Vitest/jsdom recovery notice tests (including save in progress, partial and failed results in both languages), 42 Bun rig tests, and 15 Vitest/jsdom rig timeline tests pass. A single Bun invocation of the entire mixed-runner rig folder cannot run the timeline tests without a DOM; those were rerun under Vitest/jsdom and passed. The coordinator owns the broader 187-source typecheck.

## Files

- [Storage limit translations](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🔣️.json)
- [Storage labels test](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🧪️tests/🟦️.ts)
- [Save-state notice tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🧪️tests/notice.test.tsx)
- [Rig animated-instance marking](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🔲️drawn/🟦️.ts)
- [Rig camera stage](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🎭️stage/🟦️.ts)
