# 🗜️ Compact Tree Value Controls

## Defect

A tree property row with several controls in its value column (the XLSX worksheet navigator row: a rename input and a "Remove worksheet" icon+text button) shrank the input to 6px while the button kept its 132px caption and was clipped, in a ~205px pane.

## Design

One language-agnostic rule, two implementations. Buttons in a tree value column keep their captions only if every control fits with each input at its minimum width. Otherwise every captioned button collapses to an icon cell (label stays as accessible name and title). Inputs keep at least 48px and take the remaining space.

```
need = sum(input -> 48, button -> captionPx) + gap * (n - 1)
captionsVisible = labels == "full" && (no captioned button || need <= columnWidth)
inputWidth = max(48, (columnWidth - sum(button: captionsVisible ? captionPx : iconPx) - gap * (n - 1)) / inputs)
```

Chosen: measure-based, not a fixed container-query threshold, because the needed width depends on the caption text (German is longer) and on the number of buttons (up/down/remove). The React hook measures once per column resize or content change (ResizeObserver plus MutationObserver, in a layout effect, no paint in between) and stamps `data-captions="full|icons"` on the value column. CSS hides `[data-slot=inline-label]` and the inline hotkey badge under `data-captions=icons`. No React re-render.

## Changes

React (`🧰️framework/🔨️modules/🖱️ui/🧱️elements/`):
- `🌳️Tree/🗜️value-controls/🟦️.ts` (new): `TREE_VALUE_INPUT_MIN_PX`, `treeValueControlsNeedPx`, `resolveTreeValueControls`.
- `🌳️Tree/🗜️value-controls/🪝️fit/🟦️.ts` (new): `useTreeValueControlsFit`, `readTreeValueControls`.
- `🌳️Tree/🍃️item/🟦️.tsx`: `valueColumnRef` on `tree-item-control`, hook call.
- `🌳️Tree/🎨️chrome/🟦️.tsx` (`treeItemControlClassName`): input `min-w-[48px]`, `[data-captions=icons]` hides inline label and hotkey and tightens button padding.
- `🔳️ButtonGroup/🟦️.tsx`: inside `PropertyValueColumnContext` a button always carries `aria-label` and the tooltip title, so the icon-only state keeps its name.

WGPU (`🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/`):
- `🗜️tree-value-controls/🦀️.rs` (new, `semio_ui_wgpu_layout::tree_value_controls`, registered in `🧱️layout-stack/🦀️.rs`): `TREE_VALUE_INPUT_MIN`, `resolve_tree_value_controls`, same rule, allocation free.
- `📐️flex/🧮️flex-tree/🦀️.rs`: `FlexTree::collapse_to_icon`.
- `📌️mounted_layout/📐️text-admission-and-measure-steps/🦀️.rs`: `collapse_tree_value_captions`, called from `measure_one` before a node is measured. A horizontal `Stack` that is a direct child of a `TreeRow` has its captioned `Button` children (already measured, reverse admission order) turned into `IconControl` cells when the rule says so.
- `🖌️paint/🎨️node-painting-with-driver/🎛️control-nodes/🦀️.rs`: a button paints icon-only also when its solved width is the icon cell (`bounds.w <= control_height + 0.5`), so paint follows the solved geometry, no new layout field.

Tests (shared fixture `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🗜️tree-value-controls/🔣️.json`, 9 cases):
- React law `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🗜️tree-value-controls/🟦️.ts`.
- Rust law `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🗜️tree-value-controls/🦀️.rs`, mounted in `🧱️layout-stack/🧪️tests/🥣️companion/🦀️.rs`.
- Existing `tree-helpers-2` test needed no change (it already pins the 60% grid template).

## Test output

- `vitest run` (scoped config, jsdom), tree value controls law: `Test Files 1 passed (1)`, `Tests 10 passed (10)`.
- `vitest run -t "tree helpers"` on the owned-locale suite (includes tree-helpers-2): `6 failed | 83 passed | 487 skipped`. All 6 failures are `GhostProvider` drag tests (`setPointerCapture is not a function` in jsdom); none touches the tree, button or fixture code. Not caused by this change; not fixed.
- Scoped `tsc --noEmit` over the 6 changed TS/TSX files: exit 0, no errors.
- `framework-cargo.sh test -p semio-ui-wgpu-layout-laws -- tree_value`: `test result: ok. 2 passed` (the input minimum and all 9 fixture cases, same outputs as React).
- `semio-ui-wgpu-mounted-layout-laws`: 3 passed. `cargo check -p semio-ui-wgpu-paint`: ok.

## Live measurement (headless Playwright, http://localhost:6272/, probe `compact-tree-controls-live.ts`, navigator window forced to the width)

| window | value column | label | rename input | remove button | captions |
| --- | --- | --- | --- | --- | --- |
| 205px | 100.9 | 48.9 | 78.5 | 22.4, visible | icons |
| 260px | 133.9 | 70.9 | 111.5 | 22.4, visible | icons |
| 330px | 175.9 | 98.9 | 153.5 | 22.4, visible | icons |
| 480px | 265.9 | 158.9 | 133.8 | 132.1, visible | full |
| 760px | 433.9 | 270.9 | 161.4 | 132.1, visible | full |

German (`de`): same states; the button is 148.1px captioned at 480px and 22.4px icon-only at 205px, accessible name "Arbeitsblatt entfernen". Before: input 6px, button 132px clipped at 205px.

## Open points

- No engine-level (mounted tree) Rust test of `collapse_tree_value_captions`: multi-control rows mount as retained content slots whose composition I could not reproduce in a fixture within this change; the rule itself and the compile of layout and paint are covered. In a content slot (`TreeContentFlow::Slot`) children stack on separate lines, so only a horizontal `Stack` directly under a `TreeRow` is affected. Needs a live WGPU check.
- Only `ButtonGroupItem` collapses; `Toggle`, `ToggleGroup` and `ActionGroup` captions are unchanged.
