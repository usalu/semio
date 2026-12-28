# Dialog geometry and editor input ownership

## Shared borders and space

The compact [browser fixture](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📨️UIDialog/🧪️tests/🧫️fixtures/♿️modal/compact.json) covers English and German dialogs from 640 × 420 down to 146 × 112. Before the changes a long dialog overflowed by 334 pixels, wrapped actions could hide the body, and resizing could leave keyboard focus outside the visible form.

UIDialog now gives the body and actions independent scrolling. The footer uses up to half the available height and its shared edge stays on the stationary wrapper. Short dialogs size to their content. The focus trap ignores hidden and disabled controls, reveals the wrapped target and keeps focused fields visible on resize. Long text can be read with the keyboard.

React and automatically detected borders now resolve the same scope. The previous registrations could draw two overlays. When three sibling shells arrived in one subtree the observer also painted only the first. Chromium now verifies one overlay per shell and zero after clearing their last markers. Each observer releases its own registrations.

## Editor ownership

Primary and spawned surfaces bind engagement and search to their shell root. Blur checks the originating program's live tool register and the originating window's live utility register. The tests change both after render, give the other program a different selection and exercise active sessions. A shortcut waits for earlier gestures in its shell while another shell remains responsive. The retirement harness now exercises document touch state and publication through the admitted commit callback.

## Verification

- [UI suite](vitest-dialog-geometry.config.ts) passed 521 tests in 47 files. Playwright Chromium exercised resizing, focus, scrolling, hit testing and shared edge coverage with the compiled theme.
- [Editor suite](vitest-editor-targets.config.ts) passed 896 tests in 43 files, including the independent shell check.
- [UI diagnostics](dialog-geometry-types.cjs) and [editor diagnostics](dialog-editor-types.cjs) found no errors in five and eight selected sources respectively.
- React act warnings, duplicate Three.js warnings and synthetic dropped host effect diagnostics appeared in the test logs.

## Remaining scope

These checks cover shared browser components and synthetic editor sessions. The full plugin visual review, native builds, cross-platform runs and complete monorepo audit remain open. The [native report](native-editor-targets.md) records the scheduler memory shortfall. See also [editor ownership](editor-targets.md) and [panel geometry](panel-edges.md).
