# Editor ownership audit

## React mode transition: app tool cleared by mode-local projection

The mode transition calls `resolveModeToolRegisterV1` in `🏛️ShellHost/📐️layout-hotkeys/🔸️apply-named-layout/mode-tools.ts` and writes the result to the app tool register in `applyModeChange`. The resolver returned null when the destination mode omitted the active tool. This makes the visible Tool tabs determine the app-wide active tool, although `🏗️dock-assembly/🧪️tests/tool-dock-projection.test.ts` expects the app register to survive omission from a mode dock.

Reproducer: use an app with edit mode tool tabs `["brush"]`, inspect mode tool tabs `[]`, activate brush, and switch to inspect using the ordinary mode selector or keyboard shortcut. A direct invocation of the resolver observed `{"start":"brush","target":"inspect","observed":null}`. The transition is wired through `🔎️command-bar/🔶️scope/🟦️.tsx` and layout hotkeys. The same transition path handles primary and spawned apps.

Current authored Lowpoly edit and paint modes use the same four tools, and Generation2D Edit and Generate both expose preview-eval, so those existing configurations do not alone reproduce the omission. The defect is in the shared path for a valid differing mode declaration. The mode-transition worker was notified and is implementing a correction and mounted-hook coverage.

## Other paths checked

React shortcut capture snapshots the app and window owner before dispatch; the window action input funnel rejects inactive owners. WGPU has fallback session resolution, but this audit did not establish an unguarded live call path that invokes a wrong owner. No WGPU ownership finding is asserted without that evidence.

## WGPU shell hooks: focused guest selection reaches primary

The subsequent focused-input audit found a concrete unguarded WGPU path. The norm plugin shell hook `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🔌️shell-hooks/🦀️.rs:218` emits `ShellKeyOutcome::Select` for PageUp and PageDown in a viewport with drawn entities. In `🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs:810`, the key path finds the focused session, but lines 826–829 dispatch the selection with no captured owner or window ID. `🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs:79` forwards the missing owner and line 350 resolves the session; `📄️docs/🧩️session-and-topology/🦀️.rs:84` chooses the primary if both sessions have the same controller and no window ID identifies the guest.

Reproduce with primary and spawned instances of the same norm app: focus the spawned viewport containing entities and press PageDown. The hook obtains its selection from the focused guest viewport but `interactionSelect` is dispatched to the primary instance. The generic `Verb` branch at keyboard line 833 and touch `Select` and `Verb` branches at lines 1101–1109 use the same unowned dispatch. Capture the focused session plugin and instance before calling the hook and pass that owner through dispatch; preserve window scope where the action requires it. This finding supersedes the earlier WGPU coverage note above.

## Native command routing coverage

Reviewed native command hotkeys, palette execution, explicit window arguments, and clipboard resumption. Keyboard commands resolve definitions against the focused window and `dispatch_command` selects the matching session with that context. `🔀️actions/📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs:117` then validates the live session by plugin ID, numeric instance ID, and app ID, verifies that the command is declared for that owner and active mode, and projects an explicit `windowId` through `for_window_instance`. Search-window submissions pass both the source session and its window projection in `🔀️actions/🎬️shell-actions/🎯️dispatch-action/⌨️staging/🦀️.rs:110`.

An asynchronous workspace paste retains the addressed app command, numeric instance ID, and exact `UiSurfaceToken` (`📄️docs/🧬️component/📋️workspace-paste.rs:17`). The resume path resolves the declared command owner in the captured window and rejects the target unless both instance ID and surface token still match (`🚰️frame-pumps/🧾️shell-commands/🦀️.rs:21`). Thus identical numeric instance IDs across distinct plugin or app owners do not alone establish a command-routing failure. This was a targeted source audit; no additional live stale-owner reproducer was established.
