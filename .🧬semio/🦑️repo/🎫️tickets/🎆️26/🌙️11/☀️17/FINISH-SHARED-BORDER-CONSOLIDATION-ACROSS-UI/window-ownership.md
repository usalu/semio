# Window ownership during editing, opening and recovery

## Scope

This pass covers the shared OS renderer and its tests. For earlier shared border, area and native work see the other reports in this ticket, including [list areas](list-areas.md), [native grid](native-grid.md) and [editor ownership](editor-ownership.md). This is not a certification of every editor or platform.

## Behavior

- Commands and tools stay with their program. If a pane disappears or reuses its ID, an app command proceeds without borrowing focus from its replacement. A tool still updates the app register. Only a live issuing pane gets a window action, because the manifest requires an actual window instance for that message.
- Window actions and utility changes retain the issuing mount through queueing and focus changes. Closing and reopening a pane invalidates its old input. Utility activation checks ownership again after outstanding edits settle, before writing the register, then reads the current tool.
- The mounted program projection translates full host IDs to guest IDs for primary and spawned workspaces. It preserves explicit utility clears and excludes unrelated and closed windows.
- While opening a document, the shell retains choices separately by program or window according to the document switch contract. Shell choices remain shell scoped.
- Held keys and pointer releases follow the mounted pane element. Recovery in one shell leaves sibling gestures intact. The restart test now uses the shell boundary and delivers keyboard events to the focused control.

## Verification

Language-neutral vectors cover opening choices, mounted program resolution, command and action lifetime, and held input. The tests use React Testing Library, jsdom and Lodash alongside direct register, invocation, focus and event assertions. Regression tests reproduced stale utility writes during settlement, cross-shell gesture interference, replacement focus on commands and tool messages to retired windows before the fixes.

| Check | Result |
| --- | --- |
| Window ownership, command funnel and restart Vitest | 90 passed in 7 files |
| Bun opening, keyboard and dispatch | 73 passed in 13 files |
| Bun DOM checks | 34 passed in 6 files |
| Interpreter Vitest | 338 passed in 5 files, with React act environment warnings |
| OS renderer TypeScript | 1,135 selected sources in a 7,884-file program, 8 errors |

## Remaining verification

Six diagnostics involve utilityGroups and two involve repeatMerges. Both fields are present in the Rust manifest and absent from the generated declarations in use. Prior generation attempts timed out as recorded in [document ownership](document-ownership.md). Repo capacity reported negative headroom with ten active grants at recheck. Generated sources were left untouched. A clean generation and type check, native checks and visual inspection of all editors across platforms remain open.
