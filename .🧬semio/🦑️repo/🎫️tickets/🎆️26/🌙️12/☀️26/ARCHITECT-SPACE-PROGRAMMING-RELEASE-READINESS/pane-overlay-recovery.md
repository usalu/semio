# Pane overlay owner

No authored PaneOverlay owner was found in the live checkout or retained cuts. The restored owner handles pane-local point and rectangle anchors, above/below/center/above-start placement, bounded sizing and position, passive map references and interactive graph content. Resize observation repositions the last valid anchor. The map's existing interaction law also requires a shared descendant frame, anchor coordinate properties, and hiding off-pane or missing anchors.

The neutral geometry rows include each placement, pane-edge clipping and oversize. The focused owner test independently computes clamping with Lodash. The actual graph overlay suite is mounted against a reconstructed fixture (the original fixture was absent), and the actual TiledMap interaction suite is included for its popup placement laws.

The first two managed Vitest attempts (20261228T092652048Z-17488-r55qm6 and 20261228T092759142Z-21287-up4wa1) were refused before execution because repo's tool partition was incoherent with bun.lock. The registered Node light partition subsequently enabled the scoped run.

A lightweight TypeScript transpilation produced no syntax diagnostics. The first actual consumer run (20261228T093457360Z-54809-az4jvs) passed geometry and TiledMap but exposed two graph exact-entry failures: an offset anchor can lie outside its pane while the interactive editor still needs to remain accessible. The owner now clamps interactive editors into view and hides off-pane passive map popups. The focused run 20261228T093548328Z-58850-x24mlq passed all 37 tests across geometry, actual NodeGraph overlays and actual TiledMap interaction.
