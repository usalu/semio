# s5d-order report

## Root cause
The sorted keys came from the REFERENCE record, not from the typed 5D record. `world3d_selection_json_with_granularity` and `..._with_hovered_ids` in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌍️world3d/🦀️.rs` used `serde_json::json!` (that file imports `serde_json::{json, Value}`). Without serde_json's `preserve_order` feature the map is a BTreeMap, so the bytes depend on cargo feature unification: sorted in the host-admission build, insertion-ordered in unit-2. In `host2.log` the assert's left side is `keys`, taken from the reference (`["hoveredId","ids","method","mode"]`). The production function `world_selection_json_ex` was already ordered (framework `json!`, an ordered Vec); no shadowing macro or glob import was involved.

## Fix
The two reference writers now build the record with `semio_framework_pack_json::json!` and `Object::insert("..", ..)`, so the bytes are the same in every crate (method, mode, ids, hoveredId, then optional keys). The law is unchanged.

## Gates
NOT verified: both gates are blocked by other lanes' in-flight `PagedList` migration of the puzzle snapshot (the workspace does not compile):
- `semio-framework-replication-retained`: `commit_requires_original_birth` trait bounds (01:20, host.log/host-b.log).
- `semio-s-artifact-puzzle-5d-mut-any-8` via `entities/🦀️.rs:457`: `parts: Vec::new()` against `PagedList`. Fixed here to `parts: Default::default()`.
- `semio-s-artifact-puzzle-5d-retained` (02:45, host-d.log): `PagedList` has no `reserve_exact`. This belongs to the lane doing the migration.
Logs are in `🗑️generated/s5d-order/`. After the migration lands, rerun host-admission `--lib` and unit-2 `--lib` (`LANE=s5dwin`). The law should then pass in both crates: the reference now uses the same ordered `json!` as the typed record.

## Files changed
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌍️world3d/🦀️.rs` (root fix)
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️entities/🦀️.rs` (one line, compile unblock)
