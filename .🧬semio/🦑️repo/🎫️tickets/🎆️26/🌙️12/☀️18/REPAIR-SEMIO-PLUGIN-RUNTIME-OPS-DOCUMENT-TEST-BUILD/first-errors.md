# 🩹 First Errors of `semio-plugin-runtime-ops-document` (tests)

Workspace `Cargo.toml`, revision `tree-20261218T1200`, checked on g1-m07 at 2026-12-18T23:58:30Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-runtime-ops-raw-media -p semio-plugin-runtime-ops-document -p semio-plugin-runtime-ops -p semio-plugin-runtime-ops-surface -p semio-plugin-runtime-ops-wire -p semio-plugin-reactor-jobs -p semio-plugin-reactor-surfaces -p semio-plugin-reactor-core -p semio-plugin-reactor-lifecycle -p semio-plugin-reactor-receiving-source -p semio-plugin-reactor-staged-forms -p semio-plugin-reactor-receiving-completed -p semio-plugin-reactor-turn -p semio-plugin-reactor-extension-ingress -p semio-plugin-reactor-turn-tests -p semio-plugin-reactor-turn-limits -p semio-plugin-reactor-app -p semio-plugin-reactor-wit-bridge -p semio-plugin-reactor-patches -p semio-plugin-actor-host -p semio-plugin-command -p semio-plugin-mounted-owner -p semio-plugin-build-driver-stages -p semio-plugin-builder`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/📄️document/🔐️edge-context.rs:68)

```text
error[E0046]: not all trait items implemented, missing: `original_query_actor`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/📄️document/🔐️edge-context.rs:68:2
   |
68 |  impl NativePureHost for Host{
   |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `original_query_actor` in implementation
   |
   = help: implement the missing item: `fn original_query_actor(&self, _: u32) -> i32 { todo!() }`
```
