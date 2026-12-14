# Bounded Analytical Column Lookups

The inherited second-column source used `OriginalStoreyLevels::get_in_scope`, `placement_of`, and `frame::can_emit_cold_column`. Those perform whole-string lookups for the own/target storey, building, and column type respectively; they cannot be treated as constant work for arbitrary keys.

The staged replacement uses a source-scoped column storey lookup with one-byte binary search and a shared typed wall/column world-placement owner with one-byte building search. A separate source-bound column physical owner searches the column type one byte at a time and applies the same plumb circular/rectangular profile and rotation guards. The bounded second column uses those loans; its exact point geometry remains the original `vertical_of` and world transformation.

Ticket-local donors, rustfmt-parsed only:

- `🗑️generated/storey-level-column-lookup.rs`: `fd9834fb5d7ef8242e53ab13d34f5c47570ec0454796b758bedeef3f9e3563e3`. Append inside the storey-levels module and reexport its two public types.
- `🗑️generated/ifc-scoped-world-placement.rs`: `ca321362b2f4aec17d0c2ecd2e55d5431a37ec9348e21a4c6b756d480e82852f`. It supports typed wall and column own-storey loans.
- `🗑️generated/ifc-column-physical-source.rs`: `590d6e6e80fdbba452aa72fd4e96b60f6fa26ed23cb8d4db1309b0fdfedae477`.
- `🗑️generated/ifc-second-structural-column-bounded.rs`: `6144a21144b0c4cc3dcd43c827741612c8cd17553c099e214538cc1f656afef3`.

A writer-bound alternative to the physical lookup is to expose a paid wrapper over `IfcFirstFrameProduct::section_frontier` that authenticates the original read, graph nonce, first-column profile and product. The existing private method already verifies Column kind and the profile/definition/product chain; its bare ID cannot safely establish source custody. The source proof above does not claim that graph receipt. The optional target lookup is needed only for a Storey top constraint. These donors have not been typechecked or executed; the existing IfcOpenShell fixture oracle validates the captured House column, not this implementation.
