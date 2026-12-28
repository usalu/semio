# Cargo grant peaks source audit

The current `🦀️cargo-grant/🦀️.rs` declares `#[path = "📈️peaks/🦀️.rs"] mod peaks;` and the target exists locally. Local, g1-m22, m14, m17 and m20 worktrees all report the same consumer (33,756 bytes, SHA-256 `dc41697dd03e0cf96d0c57decf108fcd1f85e2d7710b9ba1cfa11608229612bb`) and module (5,399 bytes, SHA-256 `e7d2e2ad00a1d6ffad547efde1f570399e4599ffe0c460fe4b9e73a96b55066d`).

The frozen preflight's `process.source.unresolved-module` result therefore does not describe the current m22 worktree as missing that source. It may concern its captured input or resolver; the failing capture contents and resolver execution were not independently inspected, so neither cause is established. No file was restored, and no compiler was started.
