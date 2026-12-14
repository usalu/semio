# IFC bootstrap axis page stage

Private donor `🗑️generated/ifc2x3-axis-page.rs` SHA-256 `ac10aeb5784d834924f92a8096169d253f11c714525545a1bf21aba34bee55ac` is parsed by rustfmt. It extracts the existing origin-axis donor, exact origin=1 predecessor check, existing graph append, and existing paired controlled-retirement transitions. Admission and donor creation are separately charged; close accepts cancellation and retires the donor before the page can be released.

The language-neutral transition examples are in `ifc2x3-axis-page.contract.json`; the independently compiled minimal Rust model `ifc2x3-axis-page-contract.rs` passes the denial/replay and cancellation sequences. This model does not exercise the real framework, actual grants, page size, or IFC graph.

This donor is not mounted. Its methods must be called only after an owning root authenticates original operation, generation, parent, read revision, actual origin and graph on every turn. It has not been tested or compiled in the product crate. A real stable paid page allocator and mutable borrow, full per-page byte quote, reverse-order page release, integration into the real writer, and tests under the 4,096-copy-byte grant remain necessary. A paid page cannot first be constructed inside the existing oversized writer.
