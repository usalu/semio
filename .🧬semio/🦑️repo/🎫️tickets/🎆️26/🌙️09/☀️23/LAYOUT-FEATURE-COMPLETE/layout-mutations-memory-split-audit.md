# Layout mutations compile-memory split

## Evidence

The exact source cut `fdfe09c3d889` has a 12,580-byte root mutation file, but the root `🧳️retained/🦀️.rs` mounts a large retained implementation directly into the same crate. Largest retained families are:

| Existing taxonomy family | Source bytes |
|---|---:|
| `🧳️retained/🏭️prepare/🦀️.rs` | 50,997 |
| `🧳️retained/🎚️simple/🦀️.rs` | 45,982 |
| `🧳️retained/↩️inverse/🦀️.rs` | 45,260 |
| `🧳️retained/🔺️output/🦀️.rs` | 33,455 |
| `🧳️retained/🖼️frame/👥️batch/⚠️message/🦀️.rs` | 22,964 |
| `🧳️retained/🖼️frame/👥️batch/🏭️prepare/🦀️.rs` | 20,507 |

The root `🦀️.rs` also derives the large `LayoutMutation` enum and contains the exhaustive `LayoutMutationSource::view` match. Retained files directly import `crate::LayoutMutation` and payload modules, so merely adding a dependency around the current `retained` directory would create a cycle.

## Concrete split

Create an internal `layout-mutations-core` library containing the current root enum, payload modules, `LayoutMutationSource` implementation, `KINDS`, and schema/codecs. Keep the published `semio-s-artifact-layout-layout-mutations` package as a thin facade that reexports core and a new `layout-mutations-retained` package. Move the existing `🧳️retained` taxonomy unchanged into the retained package, replacing `crate::LayoutMutation`/payload paths with explicit core imports. The retained package depends on core; core does not depend on retained. The facade reexports the same `retained`, `target`, `simple`, `parent_creation`, and `parent_content` paths, preserving wire/schema types and public names without adapters or legacy formats.

This is the smallest existing-taxonomy boundary that removes the high-cost retained inverse/prepare/frame machinery from the 2.68 GiB library unit. It does not split the `LayoutMutation` wire enum, change discriminants, or change event payloads. Cargo then compiles core and retained as separate units; the final Layout component still links both.

## Verification ports

Move the current `🧪️tests/🔬️unit`, `🧪️tests/✅️validation`, `🧪️tests/🕸️graph`, `🧪️tests/🧾️parity`, and `🧪️tests/🍰️laws` imports to the facade and retain the same assertions. Add a language-agnostic fixture test over the existing `KINDS`/canonical JSON pair, and run the existing third-party serde test mode through the facade. Add a neutral compile test asserting core has no retained dependency and retained resolves the facade's reexports. Compare descriptor bytes, `KINDS`, canonical JSON, inverse/prepare fixtures, and the published WIT exports before and after; no source fixture or event tag should change.
