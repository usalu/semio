# Launcher Checkpoint Retention and Canonical PDF Graph

13 December 2026, 22:30 UTC

Launcher build `20261213T222009720Z-48661-06xbhd` compiled the replica book with the WAL replay port. It stopped later on two unresolved requirements, `write_checkpoint_kept` in replica state and the framework hash crate in the replica-native build script.

The Rust checkpoint writer now syncs and closes the temporary checkpoint before retaining the previous slot and promoting the new one. Its existing non-retaining entry uses the same implementation. The replica-native build script now receives the same framework hash and workspace JSON libraries already declared by the package. The TypeScript resolver had omitted the previous and corrupt checkpoint paths and the previous WAL path. They now match the Rust path contract. These edits did not write or restart the running replica.

The fresh managed TypeScript state suite passed all 12 tests in `20261213T222817382Z-66828-vdazag` on snapshot `127cd3604a91`, including retained checkpoint rotation, interruption during a write, recovery from a corrupt current checkpoint, and a crash between the renames. It includes the independent Python codec oracle. The new Rust kept-checkpoint fixture and earlier Rust replay and lane fixtures still need the working new launcher. The checkpoint code and staged PDF inputs are preserved in a verified local archive, SHA-256 `b6ee5a437778d43e28a3c4e86b6505274f75a1e73aa8338d55ac49001406c434`.

A static normal/build dependency walk of the full PDF stage found no old aggregate crate under the parent or any of the three qualified components. The paths in the broader walk went through three dev-dependency edges. The managed full-stage gate now requests all four exact Wasm roots in one Cargo metadata query and refuses any occurrence of the old aggregate in the normal/build closure. It records the two focused locks only when the staged inputs and their live preimages still match.

The fresh launcher install `20261213T222704333Z-64352-qdgiw0` was active at 22:29:36 UTC in the Cargo preparation phase. Post-install probe `20261213T222816131Z-66756-9xxjzl` is followed by the editor-only graph `20261213T222834049Z-67363-21ar15` and the full four-root graph `20261213T222834046Z-67362-530moc`. The editor Wasm check and capture/browser chain are queued behind the editor lock step. End-to-end and standard-cut acceptance still need actual builds and browser results.
