# 🩹 First Errors of `semio-plugin-commit-witness` (tests)

Workspace `Cargo.toml`, revision `tree-20261214T1200`, checked on g1-server at 2026-12-14T17:32:57Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-reactor-turn-limits -p semio-plugin-reactor-app -p semio-plugin-reactor-wit-bridge -p semio-plugin-reactor-patches -p semio-plugin-actor-host -p semio-plugin-command -p semio-plugin-mounted-owner -p semio-plugin-build-driver-stages -p semio-plugin-builder -p semio-plugin-plugin-program -p semio-plugin-app-builder -p semio-plugin-ownership -p semio-plugin-peer -p semio-plugin-job-child-vcs -p semio-plugin-job -p semio-plugin-host-configuration -p semio-plugin-job-receiving -p semio-plugin-commit-witness -p semio-os-plugin-registry-schema -p semio-plugin-decl-media -p semio-plugin-decl-staged-form -p semio-plugin-decl-views -p semio-plugin-decl-tool-contract -p semio-plugin-original-job-ownership`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🧾️commit-witness/📦️packages/🦀️rust/../../📏️page-quote/🗺️plan.rs:41)

```text
error[E0599]: no method named `contiguous_at` found for reference `&PagedBytes<9223372036854775807>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🧾️commit-witness/📦️packages/🦀️rust/../../📏️page-quote/🗺️plan.rs:41:33
   |
41 |         let Some(page) = source.contiguous_at(self.offset) else { return RetainedWorkOutcome { work: 0, result: Err(invalid()) }; };
   |                                 ^^^^^^^^^^^^^
   |
help: there is a method `contiguous_bytes` with a similar name, but with different arguments
  --> 🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../../../📦️paged/📖️read/🎟️.rs:7:2
   |
 7 |  fn contiguous_bytes(&self)->Option<&[u8]>{None}
   |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🧾️commit-witness/📦️packages/🦀️rust/../../🔏️hash/🦀️.rs:43)

```text
error[E0599]: no method named `contiguous_at` found for reference `&PagedBytes<9223372036854775807>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🧾️commit-witness/📦️packages/🦀️rust/../../🔏️hash/🦀️.rs:43:37
   |
43 | ...   let Some(page) = source.contiguous_at(self.offset) else { return RetainedWorkOutcome { work: 0, result: Err(invalid()) }; };
   |                               ^^^^^^^^^^^^^
   |
help: there is a method `contiguous_bytes` with a similar name, but with different arguments
  --> 🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../../../📦️paged/📖️read/🎟️.rs:7:2
   |
 7 |  fn contiguous_bytes(&self)->Option<&[u8]>{None}
   |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
