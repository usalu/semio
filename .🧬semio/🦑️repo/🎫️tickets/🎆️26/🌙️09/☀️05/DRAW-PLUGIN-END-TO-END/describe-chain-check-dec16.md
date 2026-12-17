# Describe chain check (2026-12-16)

## Error
`semio-os-store-engine`: `projection-pack.rs` lines 384, 466, 476 call `StoreLive::snapshot_owner_ref`, which did not exist.

## Root cause
The caller was edited to borrow the snapshot root (`&Arc<P>`, passed to `P::native_pack_projection_demand(&Arc<P>)`) but the borrowing accessor was never added.

## Fix
Added `StoreLive::snapshot_owner_ref(&self, &StoreWire) -> &Arc<P>` next to `snapshot_owner`. It uses the same durable-group-root selection and does not clone the Arc.

## Changed files
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🎞️live/📥️lifted/🏪️store/📸️snapshot-reads-and-retained-replacements/🦀️.rs`

## Result
`cargo check` of `semio-plugin-describe`: 0 errors (exit 0, warnings only). No further errors surfaced. The TS snapshot-custody test only asserts `pub fn snapshot_owner` is present, which still holds.
