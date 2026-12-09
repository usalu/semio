# 🩹 First Errors of `semio-plugin-peer` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:22:02Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-runtime-ops-surface -p semio-plugin-runtime-ops-wire -p semio-plugin-reactor-jobs -p semio-plugin-reactor-surfaces -p semio-plugin-reactor-core -p semio-plugin-reactor-lifecycle -p semio-plugin-reactor-receiving-source -p semio-plugin-reactor-staged-forms -p semio-plugin-reactor-receiving-completed -p semio-plugin-reactor-turn -p semio-plugin-reactor-extension-ingress -p semio-plugin-reactor-turn-tests -p semio-plugin-reactor-turn-limits -p semio-plugin-reactor-app -p semio-plugin-reactor-wit-bridge -p semio-plugin-reactor-patches -p semio-plugin-actor-host -p semio-plugin-command -p semio-plugin-mounted-owner -p semio-plugin-builder -p semio-plugin-plugin-program -p semio-plugin-app-builder -p semio-plugin-ownership -p semio-plugin-peer`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👥️peer/🦀️.rs:177)

```text
error[E0599]: no method named `take_original` found for struct `PeerRosterFault` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👥️peer/🦀️.rs:177:54
    |
177 |             let (result, heap) = observe(|| retained.take_original(denied));
    |                                                      ^^^^^^^^^^^^^ method not found in `PeerRosterFault`
...
387 | pub struct PeerRosterFault {
    | -------------------------- method `take_original` not found for this struct
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👥️peer/🦀️.rs:182)

```text
error[E0599]: no method named `take_original` found for struct `PeerRosterFault` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👥️peer/🦀️.rs:182:61
    |
182 |         let ((fault, progress), heap) = observe(|| retained.take_original(grant).unwrap());
    |                                                             ^^^^^^^^^^^^^ method not found in `PeerRosterFault`
...
387 | pub struct PeerRosterFault {
    | -------------------------- method `take_original` not found for this struct
```
