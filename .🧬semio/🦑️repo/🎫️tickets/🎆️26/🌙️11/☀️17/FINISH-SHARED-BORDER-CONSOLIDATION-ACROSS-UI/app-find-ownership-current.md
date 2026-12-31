# App Find uses its declared shell and window

An addressed command takes precedence over the synthetic Find shortcut in the browser and WGPU. The browser resolves panel Find against the presented app instance and its current dock layout. This includes tabs moved to another anchor or nested inside a user-defined group. The mobile drawer uses its own tab arrangement. Focus and Escape check the owning shell and selected tab, and worksheet focus refuses nested shells with the same window ID.

The worksheet Find shortcut verifies the active mode's Find tool and the requested window kind before arming the app's tool register. Repeating Find reuses the armed tool. Browser focus waits for the authored query in the original window and stops if that mount, program, active window, or tool changes. WGPU retains the same pane mount, app instance, document generation, and input prefix until a frame presents that input. Editable focus keeps its usual keyboard ownership, with the established clean worksheet and its own query as the Find exceptions.

## Verification

- The browser tests cover two windows, repeated Find, retired and foreign windows, a declared command with the same verb, identical field keys across nested shells and panels, and duplicate worksheet window IDs. The moved desktop tab and mobile drawer use the same portable fixture as the SQLite check.
- SQLite independently verified five worksheet routes and two panel routes. Extracted WGPU worksheet focus retention matched SQLite in eight cases.
- WGPU Panel Find tracks the app instance, document generation, selected tab and exact published dock surface. Its extracted ownership predicate matched SQLite in five cases. Three independent SQLite cases exercised hidden and duplicate surfaces. See [the WGPU transfer and Find report](transfer-owner.md) for the exact check boundary.
- The mounted WGPU integration suite is still in the warm build lane.

## Sources

- [Portable Find ownership fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧪️tests/app-find-ownership.json)
- [SQLite checks](verify-command-admission.py)
- [Native worksheet retention and SQLite oracle](verify-native-find-focus.py)
- [Native panel retention and SQLite oracle](panel-find-check.py)
