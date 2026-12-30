# Lengths follow the project unit (units-1228)

Tree: `~/.sbct/next`. A = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## What showed bare metres before

| Row or field | Shown before (mm project) | Now |
| --- | --- | --- |
| Axis (wall, curtain wall, beam) | `0, 0 → 5, 0` | `Axis (mm)`: `0, 0 → 5000, 0` |
| Top constraint (wall, curtain wall, column, stair, ramp) | `3`, `storey top 0` | `Top (mm)`: `3000`, `storey top 0` |
| Origin, position, grid start/end, stair start, tag/leader/spot offset, support offset | `1.5, 2` | `(mm)`: `1500, 2000` |
| Boundary, holes, footprint, ramp and MEP path, plane, crop, callout, survey points | metres | `(mm)`, bulges untouched |
| Profiles, balusters, infill, stringer, void `w × h`, curtain grids, mullions, wall profile | metres | `(mm)` |
| Stair flight (well, spiral radius), roof shape (mansard height, barrel rise, gambrel run), foundation support, dimension anchor points | metres | `(mm)`, angles and shares untouched |
| Section box | `x mm, y mm, …` repeated | `Section box (mm)`, unit once |
| Camera (mixed quantities) | per part units | unchanged; `(m)` label in metre projects |
| Inferred: top elevation, rise, run length | bare metres | project unit |
| Inferred MEP section | millimetres without a unit | project unit, named once |
| Terrain contour interval, eastings, northings, map height | bare metres | project unit |
| Underlay scale ("Metres per unit") | bare metres | "Length of one file unit", project unit |
| Rule limit | bare | length or area by the rule kind |
| Property values, template default/min/max/allowed of kind length, area, volume | bare SI | project unit, typed in it |
| Schedule property columns and length filters, view filter rules | metres | project unit |
| Split wall at | `0.5` (a share, not a length) | `50%` / `50 %` |
| Place at x, y | `0, 0` in metres, read back in mm (moved the element) | `(mm)`, unchanged coordinates stay exact |

Already correct before: single number rows in the length list, typed geometry entry, tool options, chrome measures, outliner, overlay and status texts.

## Where it is done

- `A/✏️editor/🧩️entities/📏️display/📐️composite`: which numbers of a composite text are lengths, shown text, typed text back to metres, explicit units (`3 m`, `300 mm`, `10' 6"`).
- `📏️display`: `quantity_of` / `quantity_in`, `listed_label`, `typed` keeps the stored value when the shown text is confirmed.
- `setField` writes nothing when the resulting text is the stored one.

## Decisions

- Paper sizes and paper coordinates (sheet size, viewport position and table frame, annotation style sizes, cloud arc, pens, line dashes) stay in paper millimetres; their labels already name the unit.
- Command arguments typed without a unit are read in the project unit also without a view, as single number fields already did. Mutations, history, model files and exports stay metres.
- Plan drawing labels (MEP tags, annotation style units) are drawing conventions and unchanged.
- Rule scope filter strings and family formulas are expressions with their own units and unchanged.

## A field took only its first edit (framework)

`useCommitDraft` (`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views`) acknowledged a commit of a field without `publicationRevision` only when the published text equalled the typed one, so any normalised text (unit, trimmed name, decimal comma) or refusal left the draft waiting and every later commit was queued and never sent. The send's own completion now acknowledges it; a refused draft stays marked until the next commit, which is sent. Laws: Interpreter `🧪️tests/🧪️input-kinds`, fixture `🧫️draft-commits`; run with `draft-commits-vitest.config.mjs` in this folder. Confirmed in Chrome (build 17b). The live repository's `useCommitDraft` has diverged, so this hunk needs a manual merge.

## Follow-ups from the browser check

- German coordinate texts: `;` between coordinates, ` / ` between points (`0; 0 → 5,5; 0`, `0; 0 / 4; 0 / 4; 2,5`); `->`, `=>`, missing spaces, units and the `, ` form are read. A coordinate text that cannot be read is refused with `bim.set.coordinates-invalid`, which quotes the line and shows the field's own text as the example.
- "None" is offered only by optional choice rows (`display::optional_choice`); a phase of an element is never left empty.
- Names, numbers, codes, labels and titles are trimmed on commit and rename; notes, texts and descriptions stay as typed.
- Coordinate fields also take a point parted by blanks, as the entry line does (`0 0 → 6 0`).

Open: the browser agent saw no visible message for a refused phase choice in English while German showed one. The notice path (`program-dispatch`, `appFaultNoticeV1` with the shell locale) is the same for both languages and has no de-duplication; the cause is not found from source and needs a browser check. Phase "None" itself is no longer offered.

Feet and inches are shown to at most 1/64" (the finest a unit precision allows), rounded; confirming the rounded text keeps the stored value.
