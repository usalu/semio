# Place scenario PL5: row action accessible name

## Finding
The two buttons in a step row (`[data-slot=tree-row-content]`) are:
1. `button[data-slot=tree-label]` - the row label, named by its text content (no aria-label, correct).
2. `button[data-slot=action]` - the Enabled toggle. Verified live on 127.0.0.1:6022: textContent "Enabled", no aria-label, title, or aria-pressed.

`Action` in `🧰️framework/🔨️modules/🖱️ui/🧱️elements/⚡️ActionGroup/🟦️.tsx:209-232` deliberately sets `aria-label` to undefined when the control shows inline text (`ariaLabel = inlineText ? undefined : accessibleLabel`). The accessible name is therefore the visible text "Enabled", localized through `useControlInlineText`. This is not a missing-name defect; no product change was made.

## Toggle state contract (aria-pressed) - done
Schema-first `RowAction.pressed: Option<bool>` (None plain action, Some(true/false) toggle):
- Rust contract `🖱️ui/🧬️contract/🧩️component/🎛️container-roles-and-row-actions/🦀️.rs` (+ `.pressed(bool)` builder), field catalog `🧾️fields/🦀️.rs` index 6, kernel JSON mirror `🎠️kernel/📤️return/🔤️json/🖼️ui/🦀️.rs`, table kit `row_action`, wgpu panel-records literal, runtime test fixtures.
- Generated TS `🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts` and schema projection text, retained wire validator `🧵️retained/📦️wire/🧾️typed/🟦️.ts`.
- Producer: process3d `step_row` sets `.pressed(step.enabled)` on the eye action.
- Renderer: `Action` (`⚡️ActionGroup`) `pressed` prop renders `aria-pressed`; `TreeSectionAction.pressed`; Interpreter `rowTreeActions` and `TableRowActionButton` pass it.
- wgpu retained reconcile (`UiTreeItemAction`) does not yet mirror `pressed`: follow-up.

## Tests
- Rust: `a_toggle_row_action_round_trips_its_pressed_state` (wire-format test), process3d unit asserts `"pressed":true` (need hub/cargo build; not run).
- TS: Tree "Row action toggle state" (76/76 pass via repo test-file); Interpreter table "announces a toggle row action's pressed state..." (typechecks; the Interpreter test is registered through the vitest in-source suite, not run).
- `repo typecheck` on all changed TS files: 0 errors.

## Scenario
PL5 asserts the Enabled action has `aria-pressed="true"`. Needs rebuild: `🗑️generated/rebuild-request-a11y.txt`.

## Last run (pl3, old hub, old assert)
Failed before PL5's a11y check: hub console `original-turn.semantic InvariantViolated: keyed cancellation claim lost its original document` after PL4 commit, so no step was added (PL5 timeout, PL6/PL7 cascade). Unrelated to a11y; message source not located in the repo by grep (built dynamically). Needs separate triage.
