# Hub actor module recovery

The three live ShellHost imports referred to a missing, untracked module. Git history and the replica restore dry run had no source for that path. The replica conflict store retained an earlier test schema, saved as `hub-actor-recovered-schema.json`; it describes archive read, actor-bound creation, load, adoption, publication, destruction, commit, rollback, and stale/failure cases. The module was reconstructed from that contract and the current handle APIs.

The successor is prepared from the predecessor archive before adoption. Commit retires the predecessor; rollback republishes it and retires the successor. The caller's publication guard accepts either the predecessor or its successor so rollback can publish the former without replacing a later unrelated session. Actor attribution is owned by the PluginRuntime ledger: the channel adapter records it on creation and clears it on destruction, while the helper also clears on rollback and ID reuse. The browser kernel currently assigns monotonically increasing IDs using `takeNextGlobalInstanceId`.

Language-independent cases and Rust-independent TypeScript tests cover commit, rollback, load failure, staleness, and ID reuse. Repository test and release build were queued by the coordinator; their results were not available at the time of this note.

A lightweight Bun run against the production helper passed both fixture traces. Bun also parsed the helper, test, and channel adapter. This is not a substitute for the queued canonical tests and typecheck.
