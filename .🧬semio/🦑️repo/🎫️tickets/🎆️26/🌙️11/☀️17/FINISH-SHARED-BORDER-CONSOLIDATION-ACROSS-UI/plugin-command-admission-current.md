# Command ownership across browser and WGPU

The browser command funnel now reads plugin command declarations from the exact loaded program. App and mode commands resolve against the selected app. WGPU now requires an exact mounted session and a declaration at the addressed scope before ingress, shell-owned file handling, or guest dispatch. A command declared by the active app or its plugin can reach the typed guest port with zero panes. A mode command requires the live mode of its selected instance, including when a browser command resumes after a document load or an attachment.

Unqualified surface input still resolves mode and app commands in declaration order. The palette uses an explicit address for a plugin command. App-scoped file, archive, and history handling recognizes that scope before interpreting the verb. A plugin command named `saveArtifactFile`, `exportArtifactDocument`, or `undo` keeps its guest route.

The 17 shared scenarios cover declared and undeclared commands, foreign plugin and app addresses, a retired instance replaced by the same app, an inactive mode, a mode switch while a command waits, and plugin or app View commands sharing built-in file, media, or history verbs.

A separate six-case fixture verifies a window action and an app command named `inspect`. A bare input invokes the action in its owner pane and is refused in a sibling pane or with no panes. The explicit app command reaches the program from either pane or with no panes. WGPU now validates an action's local window declaration against the mounted roster before using its fallback window kind.

On native WGPU, typed app archive import and export and shell-declared media exports use the same shell transfer functions as the corresponding surface events. These routes keep the addressed session and its existing document-open requirements. App natural-file open and save continue on that same surface route. The transfer path checks a supplied pane against the mounted roster and its exact session. Plugin commands use the guest port, including when they share a file or archive verb name.

## Verification

- Tests first reproduced the browser failures. Declared palette commands were refused, inactive or changed modes reached the guest, two plugin commands were swallowed by app-specific file handling, and a plugin command triggered the app history route.
- The combined browser run passed 312 tests across 19 suites. The input funnel suite passed 30 cases through the real ownership and typed guest paths.
- Four changed TypeScript sources passed the project-config semantic checks. The changed Rust sources passed parsing.
- The compiled native action gate reproduced the missing-window defect and then passed all six collision scenarios. The compiled native command gate passed all 17 admission scenarios. The SQLite oracle agreed across both fixtures.
- The native route check reproduced typed archive and media exports bypassing the shell. It now verifies app-owned file, archive, and shell media routes and checks that plugin commands with those names stay at the guest port. SQLite verified ten dispatch outcomes covering these routes and live or retired pane addresses.
- Full WGPU integration is queued on the warm single-job Cargo lane while Puzzle 2D finishes. The tests additionally exercise shell-to-bridge routing, the projected windowless view, and the window action collision.

## Sources

- [Shared admission fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧪️tests/plugin-command-admission.json)
- [Shared window action fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧪️tests/window-command-collision.json)
- [Native file route fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧪️tests/app-file-command-routing.json)
- [SQLite oracle](verify-command-admission.py)
- [Native admission harness](verify-native-command-admission.py)
- [Native action gate harness](verify-native-window-scope.py)
