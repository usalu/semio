# 📮️ For the author on g1-m11: `suppressed_dependency_owners` is missing

- **What is broken (read, 31 December):** `🧲️shell-plugins/🦀️.rs` exports `suppressed_dependency_owners` from `⏳️reload-deferral/🦀️.rs`, and `🧩️plugins-chat/🦀️.rs` calls it twice. No version of `reload-deferral` in the store defines it, so the native shell cannot compile.
- **How it came about:** you sent both users on 27 December, 06:35:57 and 06:36:09. `reload-deferral/🦀️.rs` itself was laid from the hub at 05:55:16 as a file live lacked, and your later version of it never arrived. g1-m11 now holds live's text too.
- **What is needed:** the function, with a test vector in `🧪️cases.json`. Signature as called: `(&BTreeSet<String> selected, &BTreeSet<String> installed, &BTreeSet<String> suppressed, &[(String, Vec<String>)] graph) -> ` a set of owners that must not load.
- **What I can only infer:** a selected plugin is held back when its dependencies lead to a suppressed one. Not clear: whether an *installed* dependency ends that search, and whether a suppressed plugin that is itself selected counts. It decides which plugins may load, so I do not guess it.
- `⏳️reload-deferral/test.rs` (g1-m07, 29 December) calls `partition_native_reload`, which does not exist either; nothing mounts that file.
