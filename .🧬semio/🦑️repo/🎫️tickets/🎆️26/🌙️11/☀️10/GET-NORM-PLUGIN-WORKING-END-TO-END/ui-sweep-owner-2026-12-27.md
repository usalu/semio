# UI row action sweep — 2026-12-27

The requested Rust owner was absent from immutable cut 401c8b73f7b7 and prior cut e03366e3b875. During the audit it arrived in the live worktree, along with a TypeScript counterpart and Rust unit test. The live 1,485-byte Rust file has SHA-256 203eb62e31cf2698c6aafe8e7931cd79832664861068d421d317f6a171040d5e, identical to the authorized g1-m14 read (run 20261227T041318483Z-37126-oqfwpc); g1-m18 still reported missing (run 20261227T041318483Z-37125-rxscbq).

The live WGPU events handler now calls ui_contract::merge_swept_args, so the public export is used. At the time checked, the source documentation schema and the Rust test shared fixture had not arrived. The test module is cfg(test); no compilation was run and no source was changed. A new immutable cut is required to include the arrived source.
