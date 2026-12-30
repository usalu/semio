# Lowpoly tool scopes

The schema defines a single app-wide active tool and separate window-local utilities. Lowpoly registered brush, eraser, fill, and eyedropper as utilities in both the Model and UV window kinds. These are now mode tools in Edit and Paint; their Shift+B/E/K/I shortcuts invoke setActiveTool. Model retains move/rotate/scale; UV retains uvSelect/uvLasso/uvMove/uvRotate/uvScale. The tool takes precedence in rendered interaction mode and retained paint dispatch reads active_tool_id; UV gesture routing remains tied to its window utility. Paint settings now use tool_measures rather than window utility measures.

A neutral scopes.json drives Rust definition checks, and scopes.test.ts checks declarations and validates the fixture through Ajv. The focused command `repo tools exec --light bun -- test './✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🧪️tests/🔬️unit/scopes.test.ts'` passed (1 test, 13 assertions; run 20261227T020625433Z-3937-4uqkra). Mounted sequence fixture now sets active_tool_id for paint and active_utility_id for local utilities. Rust and browser behavior have not been independently run in this track; the coordinating release/browser tests must verify those paths and a fresh component build must include this source cut.

## Mode switching

React's named-layout mode transition cleared the application tool unconditionally in both its host register and session view state. It now retains the active tool when the destination mode declares it and clears it otherwise, using the same rule for a focused spawned program. The existing WGPU command-dispatch mode transition retains the active tool. The neutral mode-tools.json fixture covers shared, absent, missing-mode, and inactive choices; its Bun/Ajv test failed before the new helper existed and passed afterward (run 20261227T022449315Z-48695-2mk9as, 1 test, 7 assertions). The browser journey remains a separate release check.

Lowpoly's predicate is now is_paint_tool and local variables that combine app tool and window utility use active_control. Existing external wire names remain unchanged.

## 05:02 UTC mixed scope acceptance

The React shell utility action handler writes the selected window utility register and injects the existing app tool unchanged into the guest context. The app tool action writes a separate tool register. Those calls are in `🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧰️utility-and-tool-activation/🟦️.ts` at lines 46, 61, and 101.

The `window-utility-scope` journey now checks the simultaneous case. It arms app-wide Fill while UV Lasso and Model Rotate are selected, switches UV to Select, confirms the two other controls are still armed, and checks that the next UV click actually fills the model texture. The modified journey transpiled in `20261227T050209821Z-32838-ecpcag`. Browser execution awaits the current release.
