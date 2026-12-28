# Hosted editor forms

## Ownership decisions

Commands and tools belong to the active editor program. Each open document instance keeps its own typed command arguments, keyed by plugin, app and instance. Switching windows in that instance preserves the draft. Closing or replacing an instance retires its draft. OS arguments remain shared within the shell. A retained command row or tool callback expires on leaving its editor or mode, including a round trip back to the same program.

Window actions read the document of the addressed pane. Active command forms and reference choices read the focused program. Forms with the same name can coexist in separate registries by kind. Mount serials distinguish subsequent openings. A late description cannot start a read of a retired document. Default acceptance, pending values and local field state stay with their owner. Typed values take priority over document seeds.

Reference lists discard stale rows on the first render after a source or kind change and abort superseded work. Kind names can contain spaces. A vertical scrolling group limits long selections to 10 rem. Reference search, vector fields, color and nullable controls use shared rows. Vector components wrap as complete cells. Search, composition, repeated Enter and invalid inputs cannot submit the command. Literal comma shortcuts remain intact.

## Evidence

- The language-neutral cases live beside the controls and form tests in controls.json, owners.json and commands.json. The ticket harnesses consume the production sources in place.
- form-ownership.cjs passed six scenarios using React, Testing Library and jsdom, including switching and closing documents with the shell reducer. form-keyboard.cjs passed the command key cases. form-controls.cjs reproduced the previous owner's visible rows before the fix and passed delayed reply, cancellation, kind identity and eight Enter cases afterwards.
- form-browser.cjs reproduced gaps, overflow and unbounded chips. Headless Chromium passed pointer and touch layouts at widths of 168, 320 and 720 CSS pixels with 22 long selections, the real shared border component, Input and compiled theme. The harness supplies label, icon, data and numeric ports. It checks DOM geometry and scroll containment. It does not certify every painted seam or native platform.
- The editor, board, held-owner, menu, navigation, table, graph, clipboard and canvas checks passed. form-types.cjs passed focused TypeScript checks on five modules against an isolated module set.

## Integration limits

The repository test run 20261227T071804191Z-95963-0izern queued behind stage:catalog. MCP timed out after 300 seconds. The run exited 130 before Vitest began. A fleet blocker was filed. The component suite, including its locale and field identity assertions, still needs a complete run.

The extended isolated type probe reports diagnostics around host app identity, file import callbacks and command stall types. The local renderer also lacks the storage-limit and notice-words imports. The isolated probes supply ports and cannot certify a complete shell build. The full workspace and the native Windows, macOS, Linux and devcontainer matrix remain unverified.

See [editor ownership](editor-ownership.md), [navigation](editor-navigation.md) and [board shortcuts](board-keys.md) for the other editor and window checks in this ticket. This report covers the hosted form pass only.
