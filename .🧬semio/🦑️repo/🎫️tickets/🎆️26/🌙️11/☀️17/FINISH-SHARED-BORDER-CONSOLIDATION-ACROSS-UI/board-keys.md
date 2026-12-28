# Board, menu and shell input ownership

## Decisions

The event target takes precedence over stale focus. For browser-wide keyboard events the focused element is used before the active pane. An explicit surface or entry line identifies its own window. Utility shortcuts and gesture handling no longer scan siblings. Hosted app commands carry the owning program address, tools resolve in the focused mode, and a utility change captures its window generation before dispatch. Entry history is local to the hosted editor. Held actions commit at a shell, plugin, app, instance or window boundary. This preserves batching in the same window.

The board is focusable and has English and German labels. Tab and Shift+Tab consume a key only if the session changed the candidate. The Rust host and puzzle Wasm bridge now return that decision. Escape from other editors no longer cancels a peer selection or closes the peer's suggestion menu. Native board routing and 3D relocation cancellation are restricted to the active editor after shell controls and overlays have yielded.

The shared context menu uses viewport-bounded primary and submenu frames, wrapping labels and disabled explanations, and scrollable rows. The title clearance comes from the actual frame. Actions and labeled separators join the shared border. Keyboard input is local to the menu portal containing the origin and a closing menu leaves a newly focused control alone.

The renderer imported a missing received-cut roster reader. The added reader forwards the complete request through the existing checked session reader, then projects the roster through the same profile selection as the other readers.

## Evidence

- board-check.cjs reproduced ten failures before the fix. All 18 JSON cases passed through the keyboard effect using jsdom and Testing Library. board-browser.cjs verified two boards with real Chromium Tab, reverse Tab and Escape, a focused input, and no-change traversal. The browser test uses controlled sessions.
- menu-check.cjs initially found one of 19 actions participating in the shared frame and both menus responding to every key. All 19 actions joined after the fix. Six portal ownership cases passed.
- menu-browser.cjs mounted the production menu and WindowChrome with isolated shell, icon and surface ports and the compiled theme in Chromium. Twelve primary and submenu measurements passed at 156, 320 and 768 CSS pixels, desktop and touch, scale 1.5. It checked viewport bounds, no horizontal overflow, row adjacency, long labels and reasons, 24 and 44 pixel minimum targets, focus after submenu dismissal and scrolling to the last row. These checks measure geometry, not painted pixels.
- editor-check.cjs exercised the live shell callback with controlled ports. Hosted mode, tool and command dispatch passed alongside six gesture cases, nine utility shortcuts, twelve window chords, eight command and action routes, generation retirement and queued utility activation. held-owner.cjs reproduced a merged step in a sibling pane before the fix. All five owner sequences now pass.
- canvas-check.cjs covered eleven focus and key combinations. Navigation, held controls, clipboard, graph and table probes passed again. roster-check.cjs verified four reader handoffs with controlled dependencies including rejection before projection.
- board-types.cjs passed six focused TypeScript modules and partial diagnostics for the remaining included modules using limited declarations. Relative source imports were present. Tree-sitter parsed all five changed Rust sources. Neither check establishes a full build.

## Integration limits

Repo test run 20261227T064241761Z-63304-kb9tpr exited 75 on the missing reader. After repair, run 20261227T064524346Z-69833-91vxnb was cancelled during tooling promotion at the MCP timeout. Neither produced a suite verdict. The tooling issue was reported. Rebuild the Wasm bridge and run native and full application integration tests when tooling is available. The monorepo-wide inventory and verification remain open. See [earlier navigation coverage](editor-navigation.md).
