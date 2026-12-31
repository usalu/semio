# Render child generation

Release 405 used projection calls without the child generation. Live projection code already passes the composition's current generation to both snapshot overlay and original tool-run view in all three projection paths, matching the existing member render and ref-read routes. The ledger suppresses a view when captured child inputs are stale or restarting.

The neutral ticket fixture and focused test cover all three paths, verify both argument bindings, and independently exercise current, changed and restarting generations with SQLite. The Bun test passed 24 expectations. Repo limits reports the render host at 220444 of 262144 bytes, zero over. No Rust build was run.
