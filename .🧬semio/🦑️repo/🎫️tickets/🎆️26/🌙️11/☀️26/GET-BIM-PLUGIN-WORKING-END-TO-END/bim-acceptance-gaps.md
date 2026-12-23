# Acceptance gaps as browser checks

The 15 hand checks of `acceptance-gaps-1222.md` and five later ones (grouping, notes and dimensions in a section and on a sheet, BCF import, IFC export with groups and view notes, a 50 MB IFC with progress and cancel) are scripted. The marker double click is part of `markers-open-views` (section and elevation).

Nothing has run in a browser. Selectors and shortcuts were taken from the sources; expect some first-run failures that are faults of the script, not of the editor. Read the findings and the screenshot before reporting an editor defect.

## Run

All scenarios of the runner, the new ones included (the usual pinned arguments):

```
repo tools exec --light bun -- <ticket>/bim-acceptance-runner.mjs --source-root <abs> --provenance <abs> --component-sha256 <sha> --source <path> --ifc-reader installed --keep-going
```

Only the new ones: add `--scenario gaps-editing --scenario gaps-views --scenario gaps-groups --scenario gaps-annotations --scenario gaps-files --scenario gaps-large-ifc`.

Without provenance, against a served playground (no IFC read-back):

```
repo tools exec --light bun -- <ticket>/bim-acceptance-gaps.ts --url http://127.0.0.1:6307 --out <abs dir> [--group <name>] [--checks a,b] [--large-mb 50]
```

`--keep-going` matters: a failed check makes its scenario fail, and without it the runner stops there.

## Results

Each check prints `ok`, `look` or `FAILED`, writes `NN-<check>.png` and an entry in `acceptance-gaps.json`. `look` means the assertions held and a person has to look at the screenshot; the entry says what for. Every check draws the reference house from an empty model first, so a failure does not carry over (the hand list started from `?example=house`, whose coordinates the script does not know).

## Added later

`text-edit` (note, room name, tag, locked and unlocked dimension), `dimension-follows`, `viewport-move` (records the time to the first changed frame, target under 100 ms), `hidden-group-cut`; `bcf-import` uses the Import BCF button of the Issues panel; `large-ifc` checks the words and accessible names of progress and cancel. One check per group runs again in German (`<check>-de`) and both runs audit the screen for keys or placeholders shown as words and for cut-off labels without a title. The German `large-ifc` stops after the cancel.

`text-edit` needs `edit-text-1222.patch` in the build and the shell field. Its room tag is assumed at the centre of the room, and `dimension-follows` assumes the dimension anchors on the west and inner wall.

`context-pick` (plan: right click, Shift+F10, menu key, wall tool), `context-pick-touch` (long press, sent through the browser's input protocol) and `context-pick-views` (3D, section, sheet, right-drag pan), in `gaps-groups`, asked for by host-input. They tell group and single wall apart by the selected count (2 or 1). `context-pick` needs `context-pick-1222.patch` for the plan. The 3D solids are found by trying clicks around the middle of the window.

`section-pick` and `sheet-pick-hint` (in `gaps-views`, the latter also in German), asked for by the section-picking owner; they need `section-pick-1222.patch`. Element spots in the section are found by clicking a grid and reading the name in Properties. Not driven: hidden worksets and unselected design options, the storey top line, the elevation window, clicking an edge behind a room.

## Differences from the hand list

- Check 14 opens the file through the Open File command and the file chooser; dropping a file is not driven.
- Check 15 uses Rename (long list, preselection, search) and Attach to Roof (slab target).

## Files

- `bim-acceptance-gaps.ts` (checks), `bim-acceptance-gaps.test.ts` (fake page)
- `bim-editor-driver.ts`: helpers moved out of `bim-model-from-scratch.ts`, which now uses them
- `bim-large-ifc.ts` (generator), `bim-gaps-ifc.py` (read-back with IfcOpenShell)
- `bim-acceptance-runner.mjs` and its test: six scenarios, `BIM_SMOKE_GROUP`

## Tests

`bim-acceptance-gaps.test.ts` 12 pass, `bim-model-from-scratch.test.ts` 6 pass, `bim-acceptance-runner.test.mjs` 25 pass. The generated IFC opens in IfcOpenShell 0.8.4.post1; the read-back accepts a hand-built good file and rejects one without group and annotations. Strict `tsc` on the four TypeScript files is clean.
