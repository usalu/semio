# Editor search ownership

## What the shell now enforces

Window search takes shared tool IDs from the active mode and the declared choices of the app or mode’s startTool command. The primary and spawned shells use the same logic. A tool available locally takes precedence over that tool from a peer. If only a peer offers it, selecting the row focuses that mounted peer and sends the action with its window ID. A peer with an active interaction never contributes its options.

Search no longer treats a translated label as an identity. Distinct actions and commands with the same label as a tool stay selectable. The same tool presented in two languages has one entry and keeps its translated search words. Tool choices intentionally depend on the manifest ID matching the engagement ID. Undeclared suggestions stay local.

This distinction matters for saved cameras in Shooting, edits to procedural mesh selections, and previous and next value controls in CAD. These use the same suggestion structure as CAD’s actual tool rows. The earlier implementation promoted every idle suggestion with an action into other windows’ search results.

## Verification

The shared window-search.json fixture covers English and German collisions, active peer options, local actions, disabled commands, mode changes and tool ownership. The original implementation failed both new identity checks. An additional React Testing Library test exposed five focus dispatches for two valid choices. The shell now checks the committed search instance and destination before changing focus. The test switches to another mode and back, invokes old callbacks, then unmounts and retries. It covers both primary and spawned application instances.

- 912 tests passed in 45 editor test files using vitest-editor-targets.config.ts. The run logged multiple Three.js instances in the test environment.
- The TypeScript compiler found no errors in 1,247 selected sources from a program of 8,240 files.

## Coverage limits

This check exercises the React shell with real hooks and fixture manifests. It does not execute the plugin binaries, verify all plugin declarations or establish native search parity. The native search pane inspected in the wgpu command staging code reads its own engagement rows. Its cross-window tool and command coverage remains to be verified. Full visual and platform review remains open. See [schema and panel verification](schema-and-panels.md).
