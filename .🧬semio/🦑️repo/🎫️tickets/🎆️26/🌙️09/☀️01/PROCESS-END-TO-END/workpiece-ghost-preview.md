# Workpiece placement ghost browser probe

The existing Prototype supports a pointer placement ghost and cancellation for the built-in Generic Saw. Chrome/Playwright served the existing local Pages files in a fresh browser context; neither published site nor product source was changed.

## Observed sequence

In English at 1280 × 800, open Catalogue using the visible tab or button named Catalogue (if hidden, open Artifact first). Hover the treeitem named `Generic Saw — Cut`, then click that row's button named `Place capability`; plain row activation adds a step. Wait for Workpiece status `Generic Saw · Cut`, then move the pointer to the center of `getByRole('tabpanel', {name:'Workpiece',exact:true}).locator('canvas').first()`. The host `[data-window-instance-id="process-workpiece"][data-engagement-preview-json]` contained twelve segments, all `kind=segment`, `role=cut`, `state=ok`, with finite 3D endpoints. Run `20261228T073407622Z-57679-hxqc5n` exited 0.

Focus the canvas and press Escape: the open Catalogue closes, but the placement remains. Focus the canvas again and press Escape: run `20261228T073622677Z-63324-v0jmjr` observed the preview attribute disappear, the active-tool status disappear, and `Pick a tool in the Workshop, or a part to move it.` return. A single Escape in `20261228T073501256Z-59878-y7mbnq` and `20261228T073538878Z-61723-j22djs` left all twelve segments, including with focused canvas. All runs exited 0; the retained `workpiece-ghost-probe.ts` logs observations rather than asserting them.

For a gate, poll the JSON attribute and validate segment objects, then poll its removal after cancellation instead of using a fixed wait. The status verifies arming; the segment payload verifies a preview reaches the React renderer. Neither alone proves final pixels were painted. Frame comparison would be required for that stronger claim.

## Current source chain

- Process `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🛍️catalogue/🦀️.rs:167-179` attaches the explicit placement row action.
- `✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs:259-269,785-787,829,846-870,877-895` resolves pointer placement, emits status, and binds ghost JSON to the world scene. `✏️editor/👆️workpiece-placement/🦀️.rs:1028-1043` builds the state-stamped cut wireframe. Editor `🦀️.rs:504` binds Escape to engagementAbort.
- React `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx:357,756` publishes the same JSON as a data attribute and renders parsed preview items in `EngagementPreviewLayer`.

The Prototype predates the current checkout; this observes its built behavior and does not establish that the current source has been rebuilt into a release.
