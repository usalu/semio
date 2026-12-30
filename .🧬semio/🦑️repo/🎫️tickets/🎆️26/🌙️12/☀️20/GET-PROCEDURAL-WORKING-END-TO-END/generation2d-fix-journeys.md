# 🧭️ Generation 2D browser journeys, 2026-12-22

No journey has run in a browser (no server). Selectors and labels come from source reading only.

## Journeys

| Id | What it does |
| --- | --- |
| `export` (changed) | edit the width, press `mod+shift+e`, expect "Export Drawing"/"Zeichnung exportieren", choose Format SVG, Execute, verify `drawing.svg` |
| `undo-redo` (new) | `mod+z` / `mod+shift+z` against the Demo width |
| `build` (new) | empty document, catalogue Slider and Rect, keyboard connection form, slider End, preview pixels at width 3 then 10 |
| `generate` (new) | Generate mode, Add Generation, set width 31, preview pixels |

Shared pixel and graph probes: `🧪️tests/🔬️canvas/🟦️.ts`.

## Required by another owner

At the last read the app declares "Export Drawing" / "Zeichnung exportieren" (`✏️editor/🦀️.rs:270`) with format options from `svg_file::export_format_options()`.

The journey law's vectors in `…/🧪️testing/🧭️journeys/🧪️tests/🧫️fixtures/generation2d.json` must follow the new `touches`: "Draw extension" selects `["examples","export","build","generate"]`, "Flow preview host" selects `["examples","build","generate"]`.

## Product gaps found (no journey written around them as if they worked)

- Import: no journey. The only path is the shell's "Import Document…" (`🕹️actions/🗃️utility-tool-and-document-actions/🦀️.rs:124`), which opens a file chooser (`📤️document-transfer-tabs/🔶️scope/🟦️.tsx:151`); the journey framework has no upload step, and generation2d declares no file codec to import.
- A Preview widget cannot be wired by keyboard: its input port id is `""` (`🗺️dag-node-conversion/🦀️.rs:130`), which equals the value of the "Choose" option (`🔌️keyboard-connection/🟦️.tsx:34`). `build` therefore omits the Preview widget.
- A slider added from the catalogue has no accessible name: label `""` (`🧩️add-widget/🦀️.rs:39`, `🖼️dag-overlays/🟦️.tsx:775`). `build` matches it by `.*`.
- The command rows "Connect Ports" and "Remove Widget" declare no arguments and fire without the ids their payloads need.
- Command names, catalogue rows and "Add Generation" have no journey label catalogue, so those targets use `pattern` with the text from the Rust source.

## Assumptions a first browser run has to confirm

Select type-ahead on the connection form (`s`, `n`, `r`, `w`); catalogue groups "Inputs" and "Draw / Shapes" closed at start and within the rendered row window; new ids `slider_2` and `draw_shape_rect_2`; the unfilled 10 high rectangle at the canvas centre.

## Verification

- Suite law `…/🧭️journeys/🧪️tests/🟦️.ts`: failed once at load time on the generation3d matrix ("row export needs 64800 ms of 60000 ms", run `20261222T141039398Z-31733-mo8rd4`), so no generation2d assertion ran. Its generation2d fixture cases are expected to fail until the vectors above are updated.
- `repo typecheck` on the 2D journey folder and [generation2d-journeys-check.test.ts](generation2d-journeys-check.test.ts) (the 2D suite alone): queued behind the shared local-run lock for about 40 minutes, then cancelled. Neither ran.
