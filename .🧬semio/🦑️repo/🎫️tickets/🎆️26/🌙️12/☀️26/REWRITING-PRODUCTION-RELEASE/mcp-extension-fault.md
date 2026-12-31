# MCP extension request fault

Scheduler job c5cefc3d-0418-4e9f-bd22-183992075f58 failed with two E0277 errors, recorded in `cargo-artifacts-W4KS69.log`: extension router lines 77 and 89 used a framework diagnostic fault with `?` in a channel Fault return. Both exhaustion branches now construct the channel Fault directly, preserving the failure code and target/instance context. The same compiler log contains exactly those two errors. No new build was started under saturated capacity; compilation remains unverified.
