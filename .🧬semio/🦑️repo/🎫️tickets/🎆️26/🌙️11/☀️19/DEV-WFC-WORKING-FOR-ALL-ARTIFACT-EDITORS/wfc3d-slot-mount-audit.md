# WFC3D Slot Mount Audit

The live create-slot crate already depends on the domain-specific set-slot-positions crate and reexports its connect_slots and disconnect_slots modules. The latter crate's mirror mounts both components, diff and inverse. No source was changed in this audit. Scoped repo limits reported zero findings for both manifests.

The canonical Rust source closure analyzer with WASI p2 cfg measured create-slot production 22 files, 38,402 bytes, 802 lines; test 23 files, 41,943 bytes, 859 lines. Set-slot-positions measured production 35 files, 60,211 bytes, 1,246 lines and test 40 files, 74,810 bytes, 1,562 lines. Both exceed the default 32-file cap in set-slot-positions. A build was not run.

The WFC3D workspace lists both crates, and its Cargo.lock records set-slot-positions as a mut-family dependency.

## Carve

The connect/disconnect pair now lives in a dedicated WFC3D slot-connections crate and set-slot-positions explicitly reexports it. Two existing example tests moved with their snapshot imports to retain coverage while bounding the test closure. WASI p2 analyzer production/test file counts: create-slot 22/23, set-slot-positions 29/32, slot-connections 7/9. Scoped strict repo limits reported zero findings. Managed offline cargo metadata succeeded for the artifact workspace, shared WFC bridge and hub, refreshing their lockfiles. No Rust compilation was run.

The slot-connections manifest was pruned to the six directly used dependencies, including derive expansion owners. Managed offline WASI metadata refreshed all three lockfiles; their package entries agree. Strict scoped limits passed. Rust compilation remains pending.
