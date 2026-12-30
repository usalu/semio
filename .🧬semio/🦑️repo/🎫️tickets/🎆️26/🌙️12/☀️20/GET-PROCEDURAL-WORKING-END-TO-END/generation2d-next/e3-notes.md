# 📤️ e3: export and run (gap rows 9, 8, 17)

Patch `e3-export-and-run.patch`, after `2d:e2-operator-inputs`. Applies with `patch -p1 -F0 -E` on the tree `stack-tree.py tree <dir> 2d:e3-export-and-run --before` (built with the `e1` patch of 21:37). That materialisation rejected 9 other entries (`2d:18-dxf-import`, `2d:b4`, `2d:b5`, `2d:b6`, `3d:203`, `3d:420`, `3d:426`, `3d:440`, `3d:442`); e3 itself applied without a failed hunk.

## Row 9: import wires, export needs no preview

- An import adds, per scene part, the note, the `draw.io.scene` node, one preview output and both wires, in the same edit.
- **`PARTS_MAXIMUM` drops from 6 to 4**: a part now costs 8 of the 32 items of one gesture. A large drawing that took 5 or 6 parts is now refused. One shared preview would allow 5 parts, but a preview input takes one wire in the graph editor.
- While no preview window shows the document, the flow window evaluates it, or a stand-in id `generation2d-document-stand-in` if the flow window is closed too (generate mode). The document is therefore also evaluated in generate mode.
- Export after a cancelled evaluation is refused (en and de).

## Row 8: progress and cancel

- The flow window offers `capabilities.evaluation` (`flowEvalCancel`, `evaluate`), Shift+Escape cancels.
- Two new commands with their action, route, proof, refresh-touch and argument rows. A changed graph resumes a cancelled evaluation.

## Row 17: slider name

- `addWidget` creates the slider as "Slider" or "Schieberegler", by the language of the view. The name is stored in the document.

## Tests in the patch

Fixtures with Rust laws and `bun:test` oracles: `🔌️import-wiring` (graphlib, ajv), `🧫️evaluation-capability` (ajv, the renderer's `graphEvaluation`), `🧩️add-widget/🧪️tests` (ajv, the graph engine's word table). Changed: preview-eval targets fixture (new `roster` column) and its Rust and TS laws, refresh-scope and command-argument fixtures.

## Run

Nothing ran. The `test-file` run of the three new oracles stayed queued behind `one-local-run.py` for hours and was stopped. Only checked: the patch applies and reverses cleanly, and its JSON files parse.

## Unverified

- No Rust compiled or run. No type check, no `bun test`, no browser.
- Whether the host delivers `flowEvalTick` to the stand-in window id.
- Existing laws that count preview windows, hops or flow capabilities may need new expectations.
- The hub composition descriptor (`🌎️hub/…/🧩️component/🔣️.json`) does not list the two new actions yet; it needs a `components describe`.

## Not done

- A slider inserted inside a cluster (`nodeGraphEdit` insert) still has an empty stored label.
