# Native GAEB description references

The Rust GAEB decoder projects `RefRNo` to the referenced `Item` description and `RefPerfNo` to the referenced `PerfDescr` description. It resolves original `IDRef` values within the same bill of quantities, including forward links and links across categories. The description includes the target marker, the resolved target text and the position's own text. The referencing position retains its own title, unit, quantity, unit price, VAT and identity.

The decoder rejects ambiguous IDs, missing or wrong-kind targets, malformed and duplicate references, `Rep` markers without a link, and cycles. Expansion follows at most 64 links and adds at most 16 MiB of UTF-8 description text across the bill. A position with a `Ref` marker can supply wording without itself referencing a target.

Standalone X85 accepts the same local syntax. For X85 reconciliation against an X83 invitation, a description link supplies scope even when the offer omits an explicit `Description` element. An `Identical` declaration must match the request's title and projected description. X84 links can refer to an invitation and the standalone X84 decoder skips their projection.

The baseline decoder failed native assertions for forward reference wording, the depth limit and UTF-8 amplification. The referenced X85 test also reproduced modified scope rejection before its fix. The final crate run passed all 37 tests. It includes the language-independent fixtures through `decode_x83`, separate tests for nested categories and position indexes, a mixed-VAT X85 fixture and its paired reconciliation cases, and boundary tests in both reference directions.

Run the standalone crate with stable Cargo outside the repository root, an absolute manifest path, and `RUSTDOC` pinned to stable. The native verification used `cargo +stable test --quiet --locked` with `CARGO_HOME` and `CARGO_TARGET_DIR` in the ticket's generated-output directory. The cross-implementation wire validation is recorded in [reference-wire.md](reference-wire.md).
