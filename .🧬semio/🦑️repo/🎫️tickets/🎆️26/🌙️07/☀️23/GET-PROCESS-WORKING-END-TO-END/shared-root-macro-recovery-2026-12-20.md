# Shared root macro recovery

The managed descriptor failed E0432 because `semio-framework-value` reexports `shared_typed_root_projection` but the mounted projection source omitted its `#[macro_export]` definition. The 4875395034cb source cut contains the same parent projection file byte-for-byte; the only difference in the mounted shared-root child was removal of the macro. Restored the exact earlier child (SHA-256 `ac4f2da39168ba2042c750025e1bd7eeb2598afee9ca7237a5bb900e36a86824`), preserving its existing implementation and live parent. Existing projection and replication tests exercise the macro.

`repo limits` for the owning Cargo manifest passed. No compiler was started; the next managed descriptor capture must verify compilation.
