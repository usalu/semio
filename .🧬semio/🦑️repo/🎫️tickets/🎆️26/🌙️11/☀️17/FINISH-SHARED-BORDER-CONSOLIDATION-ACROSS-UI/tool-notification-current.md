# Native app-wide Tool notification context

A Tool press updates the native app register even if the app has no pane open or a sibling app has focus. A guest notification is sent only to a currently focused pane owned by the addressed app. That notification uses the pane's actual ID, kind and local utility. The guest receives the committed Tool value, and refreshes are owed as soon as the host register changes.

The shared fixture covers two panes of one kind, closed panes, sibling apps with separate rosters, the native detached-pane alias and an empty roster. The native integration tests cover the actual action funnel with neither pane nor guest port, plus refresh scheduling when the guest notification fails.

## Verification

- All 115 tests across eight browser-side suites passed. This includes the 28 program-of-window tests.
- Seven decisions from the extracted native focus, view and utility projections matched SQLite routing. Eight existing app instance activation decisions still matched SQLite.
- Four affected Rust sources parsed and the native test's shared fixture path resolves within the repository path limit.
- The mounted WGPU tests remain queued locally. The first fleet request declined the only worker described as free because that worker had no scheduler registration. The second request allows any worker and last reported waiting for its source position.
- A separate native retry reproduced a missing glTF snapshot initializer. The initializer was repaired and the glTF native verification is now using the shared build lane. [glTF verification report](gltf-provenance-audit.md)

## App-wide command follow-up

Browser palettes list explicit plugin-owned commands from the manifest, and both the native shell and the guest actor have an explicit plugin command port. The browser dispatcher calls the declaration resolver with app and mode declarations alone, so that same palette entry can arrive with a valid plugin address and still be refused. Implicit resolution by a bare action ID remains defined for app and mode declarations. The missing manifest input affects the explicit path. [Browser routing source](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts)

## Sources

- [🧩️session-and-topology/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/🧩️session-and-topology/🦀️.rs)
- [🧩️session-and-topology/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎛️prefs/🧩️session-and-topology/🦀️.rs)
- [🎯️dispatch-action/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs)
- [🪟️wgpu-window-pane-chrome/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🪟️wgpu-window-pane-chrome/🦀️.rs)
- [Shared pane fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️program-of-window/🧪️tests/tool-notification.json)
- [Browser pane verification](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️program-of-window/🧪️tests/🟦️.test.ts)
- [Native view projection and SQLite comparison](verify-tool-notification.py)

