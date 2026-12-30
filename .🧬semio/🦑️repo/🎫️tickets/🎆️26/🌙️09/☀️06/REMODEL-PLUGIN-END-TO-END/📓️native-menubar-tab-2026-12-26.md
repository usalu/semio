# Native shared menu-bar fixture

`🧪️menubar-native-tab.tsx` mounts the genuine ShellMenuBar with the existing test's shared scope, memory storage and File/Edit entries between two inputs. The companion runner checks ordinary tab order, switches File to Edit while open, and checks Tab, Shift+Tab and Escape in Chrome and WebKit. No production source was changed.

Bun's direct browser bundle traversed 1,161 modules through framework and ui-react barrels. The first attempt failed on an unrelated Vite-specific PDF worker `?url`; after externalizing it, the bundle reached Node-only test imports. Externalizing those allowed emission, but Chromium failed at module evaluation with `__promiseAll is not defined` before the menu mounted. The runner timed out waiting for the Edit trigger. This is a fixture/bundler failure, not a result about the genuine menu behavior. WebKit was not reached. The node import-map stubs in the exploratory runner deliberately throw if invoked; no production implementation is replaced. Generated bundle is disposable. The prior genuine ContextMenu fixture and DOM component tests are separate evidence and do not establish this menu-bar integration.

## Narrow imports and browser verification

MenuBar now imports its actual manifest and UI leaves, UiPreferences uses the existing platform, UI-driver and styling leaves, and the unchanged manifest-label resolver lives in a leaf re-exported by its old module. No runtime package dependency was added. Without external stubs Bun bundled the genuine component and fixture in 120 modules, 2.41 MB. The recipe from the repository root is `repo tools exec bun -- build "$T/🧪️menubar-native-tab.tsx" --target browser --outfile "$T/🗑️generated/menubar-fixture/🧪️menubar-native-tab.js"`, with `T` set to this ticket directory. Run `PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright" SEMIO_LANGUAGE=en repo tools exec bun -- "$T/🧪️menubar-native-tab-run.ts"`.

Chrome and WebKit both passed the native File-to-Edit switch followed by Tab, Shift+Tab and Escape, with ordinary traversal checked first. Focus landed on After, Before and Edit respectively. The focused menu-bar and UiPreferences suites passed 8/8 each. This fixture does not establish final Pages integration or its layout.

Focused `repo typecheck` passed for the three edited production modules with no attributed diagnostics. Five generated outputs were not refreshed and the check used their existing versions; 18 diagnostics elsewhere were outside the selected files.
