# Puzzle descriptor drift (Dec 06)

Verdict: (a) intentional refactor, not a regression.

Evidence (fresh `guest-linked-bkludhjq/🔣️.json` vs committed Dec 1/2):
- Committed: undo, redo, copy, cut, paste (editors) and copy (viewers) are in `actions`; `commands` lacks them.
- Fresh: same ids are in `commands` (editors 28/26/35 -> undo, redo, copy, cut, paste; viewers copy), absent from `actions`.
- Fresh `keybindings` still bind mod+z, mod+shift+z, mod+c/x/v (editors) and mod+c (viewers) to the same ids on the same controller; 2d editor additionally binds redo to mod+y (the keybinding diff).
- Also `undo`/`redo`/`commitCheckpoint` action ordering moved accordingly.
- 2d registry test (manifest-convergence-and-registry-laws) already lists these ids as command-class.

Action: copied fresh `🔣️.json` and `🛂️.descriptor.semio` byte-for-byte into 🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/; cmp confirms identical. No other consumer pins these action ids.
