# Native and browser window search

## Ownership and behavior

Native window search now combines the current pane’s suggestions, commands from the owning app’s resolved palette, allowed actions on that pane, and tools offered by other idle panes of the same plugin, app and instance. The peer selector accepts IDs from the active mode and the app’s startTool choices. It excludes actions from other windows, running sessions and duplicate tool IDs. A peer keeps its window identity. Where the primary dock supplies a display title, the suggestion uses that title.

The rendered native suggestions and keyboard completion, Enter and Space use the same projection. On selection, native actions and peer tools check the live offer, target, owner and mode. Staged actions reveal their form in the target pane. The app command handlers check the source window and the full command address. The native integration test exercises two panes and a stale choice when a tool starts. The full integration test still needs execution.

Catalogue windows have their own Actions pane. While idle they offer commands in search, leave guest draft callbacks disconnected and retain repeat-last. While a tool is running it owns the line. The catalogue removes a command only when its declared ID is already a tool entry. The shared fixture uses different labels for the same ID and an unrelated command labelled “Line”. The unrelated command stays selectable. Normal window search retains distinct same-name actions and commands.

## Other integration work

The wider checks caught a type import embedded in a docstring and unused viewport state. The world renderer now retains fit memory per viewport and releases a stale local hover when another surface takes ownership. Its first-visit tests use a stable input owner. The document importer compares the actual bytes after pending operations settle. The library obtains its output port from the app’s picture declaration. Paint uses the existing shell preview on the owning pane. I removed a second, unresolved Paint-only overlay reference and its unused JSON helpers. The shell preview provides progress and cancellation. This does not verify a canvas-positioned preview during pan or zoom.

## Evidence

- 961 tests in 48 editor files passed with vitest-editor-targets.config.ts, including React Testing Library, Three.js and pngjs checks. The test environment warned about multiple Three.js instances.
- TypeScript reported zero errors across 1,250 selected sources in a program containing 8,248 files.
- Tree-sitter parsed the eight affected Rust sources.
- [Panel geometry](panel-edges.py) compiled and passed 6,144 open anchor placements. It exercises extracted native geometry, including the adjoining chip and panel bounds. This supersedes the earlier capacity-only result in [panel edges](panel-edges.md).

- After connecting the catalogue test through the actual palette item converter, all 27 focused search and mode window tests passed.

- [Native selector harness](native-search.py) compiled and passed peer identity, active session and catalogue routing cases using the production Rust functions with minimal data types. The expanded run for collisions between catalogue labels and command IDs passed after the scheduler admitted the 1,024 MB reservation. See [browser search navigation](search-navigation.md) for subsequent verification.

## Limits

The repository dry run for @semio-tech/os-renderer-wgpu-shell-window-actions-rs:check timed out at the MCP boundary after 300 seconds. A later capacity check showed no job carrying that target name. The isolated checks used a 1,024 MB reservation via repo capacity run. They do not prove that the linked native shell compiles, that a full application dispatched the choices, or that each device and language has correct visual geometry. A live review across all editors on Windows, Linux, macOS and the devcontainer remains open.
