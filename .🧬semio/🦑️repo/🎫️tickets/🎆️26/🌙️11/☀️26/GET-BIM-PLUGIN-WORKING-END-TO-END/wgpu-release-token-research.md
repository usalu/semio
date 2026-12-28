# Wgpu topology token release check

The live `🔲️windows/🧩️session-and-topology/🦀️.rs` implementation already assigns `self.window_topology_action_tokens.remove(index)` to `removed` before `debug_assert_eq!`, then removes the corresponding bounded action. Therefore removing debug assertions cannot remove the token mutation. No production edit was needed.

The existing `refused_window_publication_does_not_block_a_ready_display_peer` test exercises out-of-order publication and asserts both action and token queues are empty after retries. A lightweight source and regression-structure check passed as run `20261226T184829797Z-27784-cfffzw`. That check inspects source; it does not compile or execute a release build, and the existing Rust test was not run to avoid a large concurrent build.
