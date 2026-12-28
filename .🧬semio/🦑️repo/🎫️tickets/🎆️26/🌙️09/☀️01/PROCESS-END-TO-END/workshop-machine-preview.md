# Workshop machine selection and parameter preview

The existing Prototype supports selecting an installed machine and inspecting and editing its capability parameters. This is a read-only investigation of the existing site files; the edit below was confined to a fresh browser context. No production source or published site was changed.

## Live source contract

- Process Workshop `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🛠️workshop/🦀️.rs:52-85` names installed machine rows `machine:{id}`, attaches object granularity, and binds the geometry interaction domain.
- `✏️editor/🪟️editor-impl/🦀️.rs:59-63` obtains selected IDs from the interaction view. `✏️editor/📌️panels/🔍️inspection/🦀️.rs:683-720,725-742` resolves the selected machine, renders its capability parameters with bounds, and computes assessment, tool dimensions, and duration.
- Geometry ghosts for placement are a separate path in `✏️editor/👆️workpiece-placement/🦀️.rs`. The following experiment establishes the parameter and dimension readout, not a separate 3D machine geometry preview.

## Real browser observation

Using `repo tools exec --light bun -- run` on ticket script `workshop-preview-probe.ts`, Chrome/Playwright served the existing local Pages baseline without altering it. Run `20261228T072709703Z-41736-fc2qh1` selected Generic Saw and expanded Cut. Selection settled asynchronously; inspection opened automatically and displayed ID saw, label, icon, three bounded spinbuttons, Rules: OK, Tool: 50 × 500 × 500 mm and Duration: ≈ 4 s. Run `20261228T072744265Z-42952-hsnavl` filled Kerf with 60 and pressed Enter; the displayed tool dimensions updated to 60 × 500 × 500 mm and the document became changed. Both runs exited 0.

Suggested release smoke steps, in a fresh English context after Workshop opens:

1. Click `[role="treeitem"][id$="/machine:saw"] [data-slot="tree-label"]`, then wait for the machine treeitem's `aria-selected` to become `true` and for text `ID: saw`. Avoid toggling Inspection again: selection opens it.
2. Click visible `getByText("Cut", { exact: true })`. Assert `getByRole("spinbutton", { name: "Kerf (mm)" })` is visible and has the default value `50.00`; check its min/max accessibility values 1 and 500 and the visible `Tool: 50 × 500 × 500 mm`.
3. Fill the spinbutton with `60`, press Enter, and wait for `Tool: 60 × 500 × 500 mm` and `Rules: OK`.

The prototype is an older built artifact, so it verifies observed browser behavior rather than proving the current source has been compiled into the next release. Earlier immediate inspection incorrectly appeared empty because selection was still settling and a second Inspection click hid the already-open panel; the settled experiment supersedes that observation.
