# Native Source Change Evidence

The captured `🗑️generated/native-after-receiver-checkpoint.err` names two `cargo:running-source-digest-mismatch` observations, with distinct expected and observed hashes, preceding retry attempts 2 and 3. Their paths and current modification times are:

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/📃️mounted/🦀️.rs`: 2026-12-20 16:36:15 UTC.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🎯️completion-and-owned-context/🦀️.rs`: 2026-12-20 16:37:22 UTC.

Those observations establish changed bytes at the named source paths; current mtimes corroborate the requested interval, but do not identify authors. Subsequent aggregate `graph-comparison-limit` reports at log lines 16152, 19451 and 22742 contain no source path, so these two files cannot be attributed as their causes, and deterministic aggregate drift cannot be excluded. No watcher or compilation was started.
