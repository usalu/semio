# Migration brief: whole-artifact verbs become commands

Read CLAUDE.md first and obey it: shared live-replicated worktree, no mutating git, no worktrees, re-read a file before editing, no comments inside definitions, emoji docstrings, no legacy or compat layers, English and German labels. The ticket is open; do not open or close tickets. Never wait on prompts.

Follow `command-migration-recipe.md` in this folder. The framework side already resolves a declared command id from every surface.

## Decision rule
- COMMAND: affects the complete artifact. Every Mutation verb and every Shell verb (import, export, example, document replace) whose handler needs nothing from one window.
- ACTION: affects just the current window. Camera, zoom, frame, view mode, grid, hover, engagement input, active utility; and canvas gestures that modify the artifact with the help of one window (pointer, key or drop input in window coordinates, window config, window transient).
- Decide by reading the handler: does it read window id, window config, window transient, camera, pointer or canvas coordinates? Yes: action. No and kind Mutation or Shell: command. View verbs that touch only one window's presentation: action. View verbs that switch what all windows show (example): command.
- Verbs declared inside a window kind follow the same rule.
- Verbs with `with_staging` stay actions; report them.
- Interaction, History and Clipboard verbs of the framework: leave.

## Scope
Editors and viewers of the assigned plugins only. Panels are edited by other agents: change a panel only where it dispatches through something that breaks.

## Build rules
16 GB machine, long queue; native cargo is refused by the compiler gate and must not be worked around. No `repo show`, no graph queries. Finish all edits and test updates, then ONE batched background run: `repo cargo --store=shared --configuration=prototype -- test --no-fail-fast --lib -p a -p b …`. Fix what fails.

## Report
Per plugin: verbs moved, verbs deliberately kept as actions with the reason, tests changed, true test results, anything not done. Write the table to `migration-<group>.md` in this folder; keep the chat report short.
