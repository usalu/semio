# A11y lane (2026-12-23)

Stopped by finish mode after verification. **No source file or test was changed.** `U` = `🧰️framework/🔨️modules/🖱️ui`.

## Done: claims checked against source (no browser, no test suite run)
1. Field passes nothing to the control: **partly**. `U/🧱️elements/📝️Field` renders `{children}` as is. The interpreter's `context.field` covers text, long text, file and select, so the other audit is right for those. `SliderView` and `NumberStepperView` pass only the label; the checkbox toggle passes no required or invalid.
2. Collapsed Input/Textarea is a `div role="textbox" aria-readonly`: **confirmed** (`CollapsedFieldDisplay`, only with `showLabel`). It also gets no name: `label htmlFor` points at a div.
3. Medium controls 22.4 px: **confirmed** (`--size-medium`). Whether the 2.5.8 spacing exception saves a given layout needs a browser.
4. Autofill off everywhere: **confirmed**. An `autoComplete` prop wins at render, but `applyUiFormControlBrowserDefaults` (called on focus from `U/🌓️appearance`) sets it back to `off`.
5. No focus indicator without the painter: **partly**. `formControlResetClass` removes the outline, but `shared-border.ts` attaches the painter on import, which every one of these controls triggers. No CSS fallback exists.
6. Placeholder at 0.6: **confirmed** for empty Input, Textarea, Stepper and Slider in the property column (opacity on the whole control); mixed placeholders use `/70`. Border 2.3:1: **confirmed as a token pair** (`borderElement` on `panel` 2.34), but on the rendered level surfaces it is 3.54-3.95 in the default light theme. Checker covers neither: **confirmed** (`THEME_CHROME_CONTRAST_PAIRS` excludes borders and opacity).
7. Truncated labels: **confirmed** (`truncate` in Field and Label). Clipping at 200 % (`h-medium`): needs a browser.
8. Double announcement: **partly**. Field error, stepper refusal, slider refusal and the interpreter's input refusal are separate `role="alert"` regions; whether two carry the same text depends on the plugin.
9. English name from the control id: **confirmed** (`Label`, `fallbackLabel`).
10. Unnamed radio group: **confirmed** (`RadioGroupProps` requires neither `aria-label` nor `aria-labelledby`).

## Found on the way
- Typed text in fields is painted with the element gray (`text-element`): 3.54-3.95:1 on light level surfaces, below 4.5 (computed from the theme values, not measured).
- Focus colour `activeBase` on the light `panel` paint: 2.13 (semio), 1.99 (mono), below 3.

## Ran
- Token contrast script through `repo tools exec bun` (exit 0) and a Python OKLab calculation of the level surfaces. No test files.

## Open
- Field: context giving required, invalid, describedby and errormessage to Stepper, Slider, Checkbox, Radio (claim 1).
- Collapsed display: keep the real input or textarea in the DOM, make the collapsed text presentational (claim 2).
- 24 px floor for form controls only, not the global `--size-medium` (claim 3).
- Autofill token on Input/Textarea that the focus sweeper respects. No name to give the inputs agent yet (claim 4).
- CSS focus outline for controls outside `[data-shared-border-root]` (claim 5).
- Drop the empty-state opacity and `/70`; non-text pairs (3:1) in the contrast checker and theme editor (claim 6).
- Wrap Field and Label text; replace fixed heights with minimum heights (claim 7).
- One live region per field (claim 8).
- Remove the id-derived label and fail a test or build instead (claim 9).
- Require a radio group name in the type (claim 10).
- Value text in `foreground`; focus colour on `panel` (found above).
