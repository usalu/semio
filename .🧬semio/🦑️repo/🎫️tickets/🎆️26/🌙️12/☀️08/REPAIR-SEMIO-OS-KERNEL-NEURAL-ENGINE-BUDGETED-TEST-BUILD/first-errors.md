# 🩹 First Errors of `semio-os-kernel-neural-engine-budgeted` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-08T23:31:10Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-kernel-db-security -p semio-os-kernel-db-state -p semio-os-kernel-db-index -p semio-os-kernel-db-preview -p semio-os-kernel-db-storage-neo4j -p semio-os-kernel-db-storage-postgres -p semio-os-kernel-db-storage-fs -p semio-os-kernel-db-io-registry -p semio-os-kernel-db-storage-log -p semio-os-kernel-db-storage -p semio-os-kernel-db-storage-memory -p semio-os-kernel-db-io-driver -p semio-os-kernel-db-io-core -p semio-os-kernel-db-io-core-laws -p semio-os-kernel-db-storage-driver-runtime -p semio-os-kernel-db-compact -p semio-os-kernel-db-artifact-engine -p semio-os-kernel-db-artifact-history -p semio-os-kernel-db-artifact -p semio-os-kernel-db-artifact-contract -p semio-os-kernel-db-fault-testing -p semio-os-kernel-neural-engine-budgeted -p semio-os-kernel-neural-engine-registry -p semio-os-kernel-neural-engine`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/⏱️evaluation/📦️packages/🦀️rust/../../../🌱️cache/🧪️insert.rs:18)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/⏱️evaluation/📦️packages/🦀️rust/../../../🌱️cache/🧪️insert.rs:18:44
   |
18 |  cache.retire_cold();for caller in callers{caller.retire(stock)}
   |                                            ^^^^^^^^^^^^^^^^^^^^- help: consider using a semicolon here: `;`
   |                                            |
   |                                            expected `()`, found `usize`
```
