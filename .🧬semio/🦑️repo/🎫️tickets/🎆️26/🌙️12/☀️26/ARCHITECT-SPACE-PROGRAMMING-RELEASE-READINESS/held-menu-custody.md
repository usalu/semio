# Held menu and shortcut custody

The held menu branch captured only run/close, although the actual context-menu row supplies owner() and accepts(). It closed the portal and replayed the saved callback without checking the original pane, and treated modified Enter/Space as a menu selection. It also queued modified keyboard-generated clicks without applying the menu's existing click classifier.

The menu-only change snapshots the original pane's identity and root before closing, and checks their connection and unchanged identity before running the saved callback. Modified Enter/Space remain in the generic held-key path for application shortcuts. The menu's existing accepts() rejects modified synthetic activation clicks before queueing. Handover owns separate generic key/control replay work in the same file.

The existing neutral menu-owner and shortcut corpus first failed in receipt 20261228T084519142Z-88986-8ywarm. The scoped menu subset passed all 31 cases after the fix, including six pane changes, modified chords, synthetic clicks and the unchanged-pane replay (20261228T084925814Z-2260-in95tl). No native build or packed browser acceptance was run.

After both coordinated menu and generic-control changes landed, the complete held-controls file passed 66/66 tests (20261228T085006536Z-4466-cvqj3y).
