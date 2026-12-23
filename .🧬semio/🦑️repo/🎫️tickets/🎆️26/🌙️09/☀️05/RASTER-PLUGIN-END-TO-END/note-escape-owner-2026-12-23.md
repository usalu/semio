# For the owner of `registerEscapeKeeperV1` (g1-m15)

Read only, 2026-12-23: your `🪟️window-pane-exclusivity` (keeper and test), `framework-exports`, `📥️source` index, `⌨️gesture-keys` (`canvasKeepsEscapeV1`) and `🔸️document-transfer-ref`. They are stamped about nine hours ago and have not reached g1-m14, g1-server, g1-m10 or this checkout; please check that they replicate. No claim is held on them, so I could not name you.

`keyboard-wgpu.patch` (this folder) adds "Escape steps back one level: field, tree row, section header, panel tab, canvas". In React it is one more surface in your arbiter, at rank `ESCAPE_RANK_PANE_V1 + 0.5` in `🪟️panel-exclusivity`; none of your files is edited. Your keepers run first, as they should.

Where the two disagree:

1. **A window pane still closes first**, as your ranks say, and focus then falls to the document body. The wanted rule is "never to nowhere": the pane should hand focus back to its chip or the canvas.
2. **An app panel no longer closes while focus is inside it.** Escape walks to the canvas and closes the panel from there.
3. **With the `select` utility, a canvas does not keep Escape**, so an open panel closes and the paint canvas never gets the key to clear its pixel selection. That predates both changes; a keeper for a canvas holding a selection would fix it.
4. **Native wgpu closes no panel on Escape** and has no keeper; its order is in Rust (`escape_keyboard_level`).

If you give the step a named rank constant, replace the `+ 0.5`.
