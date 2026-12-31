# Native palette and Windows menu ownership

Window rows in the native palette and Windows menu capture the declaring plugin, app, and instance. Selecting a row dispatches the focus action to that captured program even after focus moves to another editor. A stale, ambiguous, or replaced owner is refused. The primary dock cannot answer a hosted Preview request.

Previously both entry points forwarded an unowned window-kind string and selected the primary controller. The extracted Rust descriptor and resolver agreed with SQLite in eight owner cases, including sibling instances with the same controller. A native test uses the real palette and menu entry points with an open hosted pane and a closed hosted kind. The test sources passed syntax checks. The full native shell suite still awaits execution.
