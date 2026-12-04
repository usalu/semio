# Instance App Source Boundary

The failed source snapshot 34ab9555358a reported 15 files and 263,663 bytes against the unchanged 32-file, 262,144-byte boundary. The log also reports 114 files changed during the run, so that snapshot is stale.

A fresh recursive census of every explicit Rust path module from instance/🦀️.rs finds 17 files and 259657 bytes, including 1 test-only module (2899 bytes). Excluding that cfg(test) module leaves 16 files and 256758 bytes. This census is a conservative upper bound for normal compilation; it is not a reproduction of the admission scanner configuration. No additional unpathed production modules or include macros occur in this tree. `repo limits` on both the manifest and root reports no over-limit rows. No production code was changed. A fresh managed attempt is needed to verify admission and compilation.

| Relative path | Bytes |
| --- | ---: |
| 🦀️.rs | 8349 |
| 📥️staging/📨️dispatch/🦀️.rs | 1215 |
| 📥️staging/📣️host-event-routing/🦀️.rs | 1931 |
| 📥️staging/🔒️close-ladder/🦀️.rs | 35828 |
| 📥️staging/🚪️ingress/🦀️.rs | 18935 |
| 📥️staging/🪜️maintenance-ladder/🦀️.rs | 11326 |
| 🔌️plugin-app-impl/🦀️.rs | 87469 |
| 🔌️plugin-app-impl/🔒️close-terminal/🦀️.rs | 13754 |
| 🔌️plugin-app-impl/🕹️ephemeral-interaction/🦀️.rs | 5344 |
| 🔌️plugin-app-impl/🎞️media-transfer/🦀️.rs | 9915 |
| 🔌️plugin-app-impl/🔖️reserved-mount/🦀️.rs | 4500 |
| 🔌️plugin-app-impl/🎟️picker-publication/🦀️.rs | 5974 |
| 🔌️plugin-app-impl/🎟️natural-publication/🦀️.rs | 3008 |
| 🔌️plugin-app-impl/🧪️tests/quoted-close.rs | 2899 |
| 📥️staging/🏗️ctx-builders/🦀️.rs | 12764 |
| 📥️staging/🧬️composer-api/🦀️.rs | 30736 |
| 📥️staging/🧬️composer-api/📖️root-read.rs | 5710 |
