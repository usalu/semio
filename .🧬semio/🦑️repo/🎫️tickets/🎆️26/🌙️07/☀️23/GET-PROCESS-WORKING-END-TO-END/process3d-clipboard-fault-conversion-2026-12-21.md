# Process3d clipboard fault conversion

The held WASI pass reported E0599 at `next_step_id(...).map_err(|error| ClipboardError::ParseFailed(error.to_string()))`: its error is `semio_plugin::Fault`, which does not implement `Display`. `ClipboardError::Refused(Fault)` is the established typed owner and preserves the entire fault, including message, code, scope, causes and metadata. The true JSON parser path remains `ParseFailed`.

A second identical issue existed in the main editor: `ArtifactView::operation()` returns `Result<&AppOperationContext, Fault>`, and its error was also converted with `.to_string()`. Both conversions now use `ClipboardError::Refused`. The separate play editor called the same five-argument `step::clipboard::paste_emit` with only four arguments; it now supplies `doc.operation()` with the same typed fault conversion. A bounded Process3d source scan `20261221T041148422Z-1835-7ie49h` found these two call sites and the five-argument definition, now consistent.

Added two Rust clipboard tests for exact retained Fault equality on an invalid authoring seed and missing operation authority, plus a language-agnostic invalid-seed fixture. The SQLite fixture oracle passed (`20261221T041020734Z-98436-4j271i`). The real Rust tests and WASI compile have not run; the current source capture must contain the following exact live files.

- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🪜️step/🦀️.rs` — SHA-256 `7f099704a74459adba4f2f8b48054845a011a2370f0e5046763c19c69d9e5454`
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️editor-impl/🦀️.rs` — SHA-256 `8106d91ba53109ade6ca261cf64733ebdd950812987b1db26639e360c4191e52`
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play/🪟️editor-impl/🦀️.rs` — SHA-256 `09aa1b7c41d27beacb43bd81ab0cf2bf691ea4fa9476a2d7eaf8e2123ef3d78b`
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📋️clipboard/🦀️.rs` — SHA-256 `28c4f819635c9ee7c643a91c4794badb674b5778cc2858d11eb5d5add8109b36`
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📋️clipboard/🧫️fault.json` — SHA-256 `41de62f179e0fa170851b3b02465266afe2163121dfc29f65999740b00809e24`
