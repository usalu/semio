# Shared Desktop Panel Rectangle

The guarded staging script and exact replacement provide ChromeViewCtx::desktop_panel_rect, a fixed eight-anchor scan using the supplied content height. The existing anchor_rect delegates to it with its existing measured height. The unchanged band and panel layout functions remain the final geometry authority.

The extracted staged Rust helper passed a fixture covering all 256 open masks, eight anchors, and both absent and present content heights (4,096 cases). SQLite independently computed each expected column count and index, including closed-anchor fallback. The fixture stubs final geometry to verify forwarding and does not replace a staged crate build or the present-path integration test.

Artifacts: stage-desktop-panel-rect-dec13.py, canvas-desktop-panel-shared-rect-dec13.json, and check-desktop-panel-rect-dec13.py. The stage output has SHA-256 a83d87a000ffbfa34f686e520660601a91350f6f1e044ed6f534a7c061bb5533.
