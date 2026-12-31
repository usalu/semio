# Gesture ownership and dock selection

The browser gesture registry now has executable coverage for the order of candidate panes, retirement of a probe, and isolation when two shells contain the same pane ID. The former hover lookup had no runtime references and was removed. The queued release test uses the shell's live tool-choice sequence and checks that late replies cannot affect a different pane or shell.

The Dock tests retain the app tool when its tab disappears in a mode, resolve a moved tab at its updated anchor, and check that child editors refresh the exact focused pane. Their test inputs now preserve the ranges accepted by the hooks. Shortcut resolution accepts the sparse overrides produced by Settings, including the empty override that unbinds a command.

The focused checks passed two gesture tests, four release-order tests, nine Dock tests, and six command chord tests. SQLite independently checked gesture selection, release ordering, and chord override precedence. The expanded browser aggregate passed 339 tests across 23 suites, with the nine Dock cases run independently. Selected repository TypeScript checks passed for all touched roots in this slice.
