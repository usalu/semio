# Block production readiness, 28 December 2026

## Findings in the installed build (receipt bf9d8f8a937f)

Seen in the in-app browser on http://localhost:6310, 1440x900 unless noted.

| Editor | Finding | State |
| --- | --- | --- |
| 2D, 3D, 5D | Inspector rename reverts, no undo entry, no message. Reproduced in focused headless Chrome: 9 of 9 cases (three editors, each with Tab, click elsewhere and Enter) | cause confirmed: the field commits on blur but was bound to `Change`, and the host dropped the unbound commit silently. Fixed in source (shared `InputBuilder` and host refusal), not built yet |
| 3D | Viewport click and hover refused: `worldPick` and `setHover` are undeclared actions | confirmed in console |
| 5D | World camera refused: `setCamera` is an undeclared action | confirmed in console |
| 3D | 11 vortices listed, none visible on the part | confirmed |
| 2D | 11 handles listed, one dot visible | confirmed |
| 2D, 5D | Drawing opens outside or at the edge of the view | confirmed |
| 3D, 5D | Mesh is near-black. The forest model states only a black base colour, which glTF treats as bare metal. It now gets the theme's neutral surface; authored white, dark or textured materials stay | fixed in source, not built |
| 3D, 5D | World stayed empty for 15 s or more in the in-app browser pane. Not representative: headless Chrome draws the mesh after a median of 3.1 s cold and 2.7 s warm (`block3d`, 3 runs, load about 16). Likely cause: the hidden pane paints no frames, and both the mesh request and the progress display waited for one. Both now start without a frame | fixed in source, not built |
| all | Actions menu lists internal setters | confirmed |

## Lanes

Build, 2D editor, 3D editor, 5D editor, renderer and opening, edit path. One lane compiles; the others edit sources and run light tests.

## Release gate

1. The current source compiles for the browser guest.
2. `🧪️edit-journey.ts` and `🧪️pages-smoke.ts` pass on the candidate.
3. The coordinator checks the candidate in the browser.
4. Only then is it promoted to `/Users/ueli/Documents/blocks.semio-tech.com`. The user commits and pushes.

## Release source

Frozen copy made on 28 December 2026 at 21:23 (`🗑️generated/frozen-source-sha256.txt`, 192,990 files). Tests, type-check, guest and site are all built from it. Fixes go to the live tree and are copied over one by one.

## Gate

| Condition | State |
| --- | --- |
| 2D separate editor tests | 4 of 4 passed, before the copy |
| Undo after switching the example | passes in 3D and 5D; was a real fault; 2D rerun pending |
| `every_saved_document_reopens_in_a_fresh_app` | passes in 2D, 3D and 5D |
| 3D and 5D editor tests | 3D 53 of 61, 5D 53 of 57; fixes await reruns |
| Edits refused with `operation identity source exhausted` | open, may be a product fault |
| Peak stack of the 3D app in an optimised build | to be measured; the test overflow came from its harness |
| Action ids in descriptor and source agree | fails until regenerated |
| Full type-check | not run since the fixes |
| `🧪️edit-journey.ts` on the candidate | not run |
| Coordinator's browser check | not run |

## Known gaps accepted for this release

- 2D does not remember pan and zoom after a reload. It needs a stored setting with its own schema and is not a small change.
- 5D documents with more than 4,096 entries cannot be edited, only viewed and exported.
- Meshes above 512 KiB stay in the browser that imported them and export only as GLB. The Puzzle catalog accepts at most 750 kB per mesh.
- The tree search is hidden by the framework in larger documents.

- `.sbrep` import is hidden: it accepts sources of at most 4 KiB and only simple solids.

## Unproven

- Undo after switching the example brings back the edited document. The test `switching_the_example_over_an_edit_keeps_the_edit_one_undo_away` has not run yet. A failure blocks the release.

## State on 29 December, 03:05

Releases built so far (none promoted; `~/Documents/blocks.semio-tech.com` still holds the old build):

| Build | Guest | Web shell | Result in the browser |
|---|---|---|---|
| B | B | B | 2D, 3D, 5D main steps pass; mesh import passes; 2D marquee pans when something is selected |
| B2 (`df98c424a693…`) | B | brush, picker, marquee, edit kept on editor switch | those checks pass, except the brush, which the memory guard ended |
| B3 (`a695c0f69fcd…`) | B | B2 + panel tab press, keyboard opening | 39/39 main steps, panels by mouse and touch 36/36, surface brush passes; panel keyboard use mostly fails |
| C | C, compiling since 03:04 with a 2560 MB grant, one job | everything below | not built |

New in C, not yet proven in a browser:

- 3D camera kept over edits and reload; 2D and 5D view kept over reload (Rust).
- Export: Rust names the parts, the browser writes GLB, glTF, OBJ, STL, PLY, PNG. B3 writes a 12-triangle box for an imported mesh, and by reading also for shipped examples.
- Panels by keyboard: focus moves in, one Escape closes, focus returns.

Conditions for promoting C: main steps, export journey, camera and view memory, panel keyboard, mesh and German pass in the browser; 3D, 2D and 5D editor packages, modes, commands and exchange are green natively on the same state. A run that the memory guard ended counts as not tested.

Lessons of the night:

- A cargo run without a grant is ended as soon as macOS reports memory pressure. Use `repo capacity run --memory=… --cpu=1`, ask for top priority, and run neither a browser nor tests beside it.
- Keep `scratchpad/guest` until the release is out; without it every guest is a full rebuild.

Open after the release: native shell must refuse the mesh parts list (it would likely save it as a mesh file); Puzzle plugin exports write boxes (blocker g1-m16-1191); the framework undo default (`🐍️replay-default.py`); equation and forms crates.
