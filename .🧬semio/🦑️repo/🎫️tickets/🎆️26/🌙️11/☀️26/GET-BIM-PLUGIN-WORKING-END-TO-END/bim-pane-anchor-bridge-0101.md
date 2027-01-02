# Pane epoch read bridge

The [staging builder](bim-stage-pane-anchor-bridge.ts) pins the 177-path custody review and adds the epoch captured by WindowTransientAuthority to WindowTransientSnapshot. Both capture paths populate it from the same partition authority; duplicate and refresh preserve the original capture. The generated one-path review has SHA-256 `f1af79215a51be07fe6c6f237f67d88d022d46bf496ee157c441782aa7934789`.

The [focused test](bim-pane-anchor-bridge.test.ts) passed in run 20270101T065210414Z-25656-qc9y97: one test, eight assertions, including third-party Rust syntax parsing. This does not compile Rust. No Plan or Section anchor or page validation was changed; the bridge alone does not invalidate a cursor. In particular, None cannot distinguish untracked from retired without an explicit enabled capability and admission check. The authenticated lifecycle remains disabled. No live source was changed.
