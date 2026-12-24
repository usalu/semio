# A11y lane (2026-12-23)

`U` = `🧰️framework/🔨️modules/🖱️ui`. No Rust compiled, no browser.

## Fixed
1. Stepper/slider in a Field: description, required, invalid, errormessage (`controlFieldValidation`; Interpreter passes `context.field`). Slider says "Required" through its description (`aria-required` is not allowed on `slider`). A refusal equal to the field error is not a second alert.
2. Collapsed Input/Textarea: the real element stays mounted (invisible, labelled); the collapsed text is `aria-hidden`.
3. Autofill: `autoComplete` token survives the focus sweeper (`uiFormControlBrowserProps`); input kinds email/url/tel carry it (only Forms uses them). No contract change.
4. Field/property labels wrap; Input, Textarea, Stepper, Slider row, select triggers use minimum heights.
5. `Label` throws for an id without translation; `RadioGroup` requires a name (type and throw). Stories register their labels.
6. `--layout-target-min` 24 px (thumb and checkbox grow hit area only); typed text `--field-ink`; empty-state opacity 0.6 and `/70` removed; light `borderNormal`/`borderElement` gray -> dark-5-9 (regenerated TS/Rust/Python tokens); `--focus-stroke`; checker covers borders, focus stroke, placeholder on muted.

## Tests
- New: `U/🧱️elements/📝️Field/🧪️tests/{♿️control-state,🔠️text-growth}`, `✏️Input/🧪️tests/🪪️autofill` + collapsed cases in `🧩️component`, `🏷️Label/🧪️tests/📛️naming`, contrast suite. Run: `lane-a11y-vitest.sh <filter>...`; `bun:test` files through `ts-tests.sh`.
- Changed to the new law: tree-helpers opacity (3), shared-border roots, puzzle3d-settings `truncate`, contrast fixture, two tests that relied on invented label names.

## Ran
- Vitest, all of `U` plus Interpreter: 2450 pass, 107 fail, 241 of 366 files "failed" (includes `bun:test` files Vitest cannot load). The pre-change baseline covered 15 files only (25 failures), so the rest were judged by reading the errors: missing Chromium, `PointerEvent`/`scrollIntoView` not in jsdom, and assertions in areas not touched here. Step 6 added 4 failures (old opacity), since updated; no new names remain.
- bun: contrast 9, association 9, Textarea 1, control-port 33 pass; styling suite 88 pass, 1 fail (missing dev `🌐️.html`); frame-law-static 1 fail (existing rounded/shadow classes).
- Renderer config (8 filters): 190 pass, 4 fail before the puzzle3d fix (then 7/7): spreadsheet completion order (2), Chromium (1); missing `📐️Canvas2dHost/🖱️cursors` import.
- No type check.

## Open
- Checkbox and toggle in a Field get no required/invalid; segmented `ToggleGroup` radio may be unnamed; `useControlAccessibleLabel` still humanizes `ui.*`/panel ids for button names.
- wgpu: focus stroke mix and field ink not mirrored; Rust tokens not compiled, Rust parity fixtures with the old light gray may need updating.

## Look at in the browser
- Collapsed Input/Textarea (also stacked overflow, click places the caret), long labels in the property column at 200 %.
- Light theme: darker borders and field text; focus stroke; 24 px rows in trees/tables; email/phone autofill popup.
