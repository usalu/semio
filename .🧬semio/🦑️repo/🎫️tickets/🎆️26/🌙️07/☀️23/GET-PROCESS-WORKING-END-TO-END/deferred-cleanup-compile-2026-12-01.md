# Deferred Cleanup Compilation

The recorded WASM build failed to resolve `plugin_deferred_live_cleanup_runnable` from `semio_plugin_runtime_instances::inst_cleanup_turns`. The function now exists as a public item in the current shared `🔁️cleanup-turns/🦀️.rs`, and `📦️instances/🦀️.rs` publicly exports that module. The reactor turn calls the matching function. The shared source has therefore moved beyond the failed compiler input; no duplicate implementation was added.

The existing language-neutral truth table `📦️instances/🧪️tests/deferred-cleanup.txt` and its Rust law cover all combinations of ingress, starvation and pending work. They specify that pending cleanup is runnable with fresh ingress or when maintenance was not starved. The next WASM build must confirm compilation against the current shared files; no competing build was started.
