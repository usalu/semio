# Atomic inspection source

The frozen build saw `atomic-group.rs` declaring `#[path = "atomic-inspection.rs"] pub mod inspection`, but the named source did not exist in the live tree or the Git index. A read-only framework, plugin and hub Rust search found no `atomic_group::inspection` consumer or matching implementation. The incomplete claim store and unsupported agent inbox did not establish an owner.

While the file was being investigated, another shared worker removed the declaration; no inspection implementation arrived and this task did not modify the source. The current replication-wide source reader preflight reads 30 crates with zero refusals; causal contains 15 files and 2,917 active lines. That validates source closure, not the existence or correctness of an atomic-inspection feature. Confirm the intended inspection contract and owner before claiming that functionality exists.
