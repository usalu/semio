# 🖊️ BIM drawing and detailing editor tools (2026-12-23)

Written in `~/.frz/features1223` only. **Nothing was compiled and no Rust test ran.** Checked: the new `.rs` files parse (`rustfmt`); the detailing Python oracle passes; closure sizes of the three touched crates.

`A` = BIM `🪆️subsets/✳️any`, `I` = `A/🧬️schema/💡️inferences`, `E` = `A/✏️editor`.

## Done
- **Angular, radial, diameter dimensions**: `I/🪧️annotation-layout/🌀️curves` (layout, text, lock difference), `DimensionLayout.curve`, drawn in `plan-linework/📏️notation`.
- **Tools** (11): `dimension-angle/radius/diameter`, `spot-elevation/coordinate/slope` (`E/🧵️gestures/📏️annotate/🌀️curved`); `detail-line`, `detail-region`, `insulation`, `break-line`, `callout` (`…/🖊️drafted`). Each with preview, utility row, hotkey (`alt+d j n q k v w y i x z`), arm command, ribbon menu, args bridge, EN and DE label and prompt.
- **New crates** `detailing` and `spots` (workspace and `📜️script.ts` rows added, `Cargo.lock` not updated): lines, regions with `hatch` patterns, insulation, break lines, reference callouts, callout bubbles of detail views; spot elevation, coordinate (georeference) and slope from element solids.
- **Drawing**: `plan-linework/🖊️drafting` draws details and spots in the storey plan, plan views, sections/elevations and drafting views; SVG and PDF follow the linework. Plan step gets the solids its spots read as parents. Dependencies and `READS` extended.
- **Tests**: detailing fixtures, oracle and unit tests; two spot unit tests.

## Left
- **Hatches on materials** in plan and section: not done here. `view-linework/🦀️.rs` mounts a `🖌️graphics/🦀️.rs` another agent is writing (missing when I looked), and `I/🖌️graphics` exists; material `cut_hatch`/`surface_hatch` belongs there.
- **Keynotes**: no editor (create/assign commands, panel, schedule rows); only the existing keynote tag printing.
- **Properties**: no property rows, outliner entries or picking/selection/context-menu rows for spots and detail items, so they cannot be edited or deleted in the editor yet; dimension kind shows no own rows.
- **Drafting views**: they draw, but no command creates one and no window opens one.
- **Detail components**: not drawn and no placement tool.
- **Callout tool with pointer crop creating a detail view**: only the reference callout exists; `set-view` `callout` and `set-viewport` `detail_number` have no editor rows.
- **Options**: region `pattern` and insulation `width` / break `size` are read from tool options that no options bar offers (defaults `diagonal`, 0.2 m, 0.3 m); holes and arc segments cannot be drawn; line styles cannot be chosen; region `colour` is not representable in linework (solid patterns and coloured regions draw as cut regions).
- **IFC** export/import of the new annotations (design §3.3–3.5), DXF check.
- Storey-plan hatches and spot text use 1:100; a plan view at another scale redraws details at its own scale.
- No tests for the curved dimensions, the tools or `plan-linework/drafting`, and no third-party (Shapely) comparison.
- Fault texts of refused tools are the generic `bim.tool.rejected`.

## Watch at first build
- `plan-linework` closure is 30/32 files and 3952/4000 lines (262,144 B limit: 221,590): the next addition needs a split. `quantities` 17 / 3536, `coordination` 16 / 3283.
- Utility icon names were chosen from the generated icon list; the crate graph and the lock file are unverified.
