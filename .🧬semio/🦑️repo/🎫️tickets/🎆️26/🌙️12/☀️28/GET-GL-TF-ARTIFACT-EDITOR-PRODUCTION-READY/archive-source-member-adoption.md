# Test-feature verified member adoption

The same private `SourcePackage` now moves only the complete original `MemberReady` body into a controlled staged owner, funds the existing collection slot, adopts that exact body into the same collection, and commits its reserved ledger once. Repeating the commit checks the same Source/ordinal and leaves the ledger unchanged. The actor never exposes its provisional or partially adopted body as a snapshot. Cancellation retires any unadopted staged body, then the member, the partial collection, and finally allows source retirement.

The existing neutral fixtures cover stored and deflated successful bodies, prior committed package custody, denied grant, repeated commit, bad CRC, partial output cancellation and cancellation immediately after handoff before adoption. The independent Python `zipfile` oracle passes both valid and bad-CRC fixtures; tree-sitter parses the modified Rust sources. These tests are staged only: native Rust type checking and execution have not run, so no verified receipt/cancellation claim is made yet.

The intake remains at `MemberReady` after commit. It must still be acknowledged, actor per-member flags and provisional owners safely reset, subsequent directory candidates handled with one global index, final intake closure paid, and one complete usable snapshot handed to parsing/publication. No live command or production codec is changed; the separately recorded local-header cross-check gap remains.

Changed focused test inputs under `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/📦️package`: `🧵️intake/🧭️preflight/🦀️.rs` and `🧵️intake/🧭️preflight/🧪️tests/🦀️.rs`.
