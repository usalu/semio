# 🩹 First Errors of `semio-os-command-tests` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:44:46Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-canonical-json -p semio-os-store-operation-wire -p semio-os-store-document -p semio-os-store-child -p semio-os-store-ephemeral -p semio-os-inference -p semio-os-directory -p semio-os-directory-client -p semio-os-directory-client-tests -p semio-os-directory-binary -p semio-os-directory-access-policy -p semio-os-directory-tests-1 -p semio-os-directory-tests-2 -p semio-os-directory-browser-actor -p semio-os-directory-check-in -p semio-os-directory-schema -p semio-os-playbook-contract -p semio-framework-artifact-playbook-playbook -p semio-os-spr-cli -p semio-os-command -p semio-os-command-tests -p semio-os-history-codec -p semio-os-history -p semio-os-history-identity`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/🧪️tests/🧷️companion/📦️packages/🦀️rust/../../../📔️registry/../../🧪️testing/📔️registry/🧬️mutations/📛️rename-mini/🧪️tests/🔬️unit/🦀️.rs:9)

```text
error[E0433]: cannot find `protocol_laws` in `semio_os_spr`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/🧪️tests/🧷️companion/📦️packages/🦀️rust/../../../📔️registry/../../🧪️testing/📔️registry/🧬️mutations/📛️rename-mini/🧪️tests/🔬️unit/🦀️.rs:9:23
   |
 9 | ...   semio_os_spr::protocol_laws::assert_mutation_inverse_sum_law(&MiniMutation::RenameMini(RenameMini { new_name: new_name.into() ...
   |                     ^^^^^^^^^^^^^ could not find `protocol_laws` in `semio_os_spr`
   |
note: found an item that was configured out
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📦️packages/🦀️rust/../../🦀️.rs:53:9
   |
51 | #[cfg(any(test, feature = "protocol-laws"))]
   |          --------------------------------- the item is gated here
52 | #[path = "🧪️tests/⚖️protocol-laws/🦀️.rs"]
53 | pub mod protocol_laws;
   |         ^^^^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/🧪️tests/🧷️companion/📦️packages/🦀️rust/../../../🧬️mutation-laws/../../🧪️testing/🧬️mutation-laws/🧬️mutations/➕️add-counter/🧪️tests/🔬️unit/🦀️.rs:12)

```text
error[E0433]: cannot find `protocol_laws` in `semio_os_spr`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/🧪️tests/🧷️companion/📦️packages/🦀️rust/../../../🧬️mutation-laws/../../🧪️testing/🧬️mutation-laws/🧬️mutations/➕️add-counter/🧪️tests/🔬️unit/🦀️.rs:12:23
   |
12 |         semio_os_spr::protocol_laws::assert_mutation_inverse_sum_law(&CounterMutation::AddCounter(AddCounter { delta }), &base).await;
   |                       ^^^^^^^^^^^^^ could not find `protocol_laws` in `semio_os_spr`
   |
note: found an item that was configured out
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📦️packages/🦀️rust/../../🦀️.rs:53:9
   |
51 | #[cfg(any(test, feature = "protocol-laws"))]
   |          --------------------------------- the item is gated here
52 | #[path = "🧪️tests/⚖️protocol-laws/🦀️.rs"]
53 | pub mod protocol_laws;
   |         ^^^^^^^^^^^^^
```
