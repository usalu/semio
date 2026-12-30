# Window config inputs for app commands

A retained app command can read settings from an exact attached pane while retaining its original dispatch context. The typed command and untyped retained emission paths both allow an explicit config input with any factory publication contract. The original publisher still rejects window config mutations when the factory lacks the window config publication lane, before beginning any window config write.

Typed capture and bounded partition preparation validate the same roster, id, type, and registered owner. Typed capture reads the target partition directly and avoids cloning or rescoping the dispatch view. Commands that do not name a target continue to read the addressed pane, falling back to focus for panel dispatch. Missing partitions are refused without initializing them during capture.

Lowpoly's camera-based UV projection can use this contract to read a model pane’s camera from the UV pane. The app command retains its artifact publication contract, and model camera controls remain pane-local when the Lowpoly integration lands.

## Verification

- SQLite independently resolved the six portable cases, covering sibling, self, dispatch fallback, missing address, wrong kind, and unmounted partition.
- The Rust compiler parsed seven changed Rust sources. The native runtime regression in `semio-plugin-tests-17` is queued through `repo test-rust`.
- Lowpoly’s focused native build and the WGPU window retirement check were still running or queued at this checkpoint.

## Sources

- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/🧭️owner-registry/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/🧭️owner-registry/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/📥️emission/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/📥️emission/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/♻️publication-retirement-authority/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/♻️publication-retirement-authority/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/♻️publication-retirement-authority/window-config-input.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/♻️publication-retirement-authority/window-config-input.json)
- [window-config-input-oracle.py](window-config-input-oracle.py)
