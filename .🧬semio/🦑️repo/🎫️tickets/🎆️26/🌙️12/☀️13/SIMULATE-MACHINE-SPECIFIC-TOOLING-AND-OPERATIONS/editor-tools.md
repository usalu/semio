# Editor Machine Selection

The catalogue lists capabilities of installed workshop machines, presents stock and rule failures, and sends both machine and capability IDs for direct creation or positioned placement. The viewport and tree context menu now exposes the same installed machines and capabilities as a localized nested placement chooser with blocked reasons. The chooser arms the selected capability; selecting a leaf before placement determines the input piece.

The workpiece toolbar no longer offers the generic Cut, Drill and Attach utilities. The generic piece creation and insert-before commands, definitions and retained registrations were removed; the tree no longer offers those actions; the command input no longer arms generic utilities. Selection, isolation, replay and history remain available. The language-neutral menu fixture records the installed capability addresses and row action contract; Rust tests parse it through serde_json.

Verification: repo format --check passed on the artifact panel and its test; repo limits reported no limit exceeded. `repo test-file` failed before execution because the build script imported missing `readRemoteCacheRefusalReasonsV1`. The exact dry-run Cargo route was started through `repo cargo` with the native fallback; it is compiling dependencies, but its generated log was removed while the process was running; only its exit status will remain available. The workpiece owner subsequently added sole-window fallback with ambiguous-window refusal and integration coverage for panel-origin arming.

## Face Drag Removal

Removed the unaddressed worldFaceDragEnd command, retained-tool registration, action decoding and workpiece push/pull gesture projection. The workpiece explicitly sets faceDragActive false while preserving capability placement. Updated the neutral workpiece interaction fixture and serde-based tests, retained gesture transaction tests under worldPointerDown, and removed the unused face-drag rotation helper. A repo tools exec Bun structural check passed for command absence, disabled face drags and preserved placement declarations; fixture formatting passed. Native compilation was not started for this slice while the existing managed compile runs.

## Playground Refresh

The normal refresh route is repo dev playground process3d react prototype. It refreshes catalogue/session and stale boot components, activates changed artifacts, then serves a private per-agent instance. S_OS_PORT selects a free port; otherwise an instance port is allocated. A running instance with the same agent, variant and profile can be reused instead of replaced. --fresh-lane rebuilds in a fresh compiler lane; --serve-existing intentionally serves an already published activation. The existing :6022 server was left untouched.
