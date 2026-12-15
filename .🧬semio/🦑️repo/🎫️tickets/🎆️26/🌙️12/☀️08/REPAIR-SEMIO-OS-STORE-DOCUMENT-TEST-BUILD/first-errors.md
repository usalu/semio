# 🩹 First Errors of `semio-os-store-document` (tests)

Workspace `Cargo.toml`, revision `tree-20261214T0000`, checked on g1-server at 2026-12-14T11:23:28Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-store-tests-10 -p semio-os-store-tests-01 -p semio-os-store-original-batch-abort-tests -p semio-os-store-space-schema -p semio-os-store-snapshot-clone -p semio-os-store-cursor -p semio-os-store-test-support -p semio-os-store-canonical-json -p semio-os-store-operation-wire -p semio-os-store-document -p semio-os-store-child -p semio-os-store-ephemeral -p semio-os-inference -p semio-os-directory -p semio-os-directory-client -p semio-os-directory-client-tests -p semio-os-directory-binary -p semio-os-directory-access-policy -p semio-os-directory-tests-1 -p semio-os-directory-tests-2 -p semio-os-directory-browser-actor -p semio-os-directory-check-in -p semio-os-directory-schema -p semio-os-playbook-contract`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📦️packages/🦀️rust/../../📜️history/💧️hydration/🚶️hydration-step/📦️pack-scan-and-fold/🦀️.rs:34)

```text
error[E0599]: no associated function or constant named `decode_pack_from_source` found for type parameter `P` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📦️packages/🦀️rust/../../📜️history/💧️hydration/🚶️hydration-step/📦️pack-scan-and-fold/🦀️.rs:34:24
   |
 5 | impl<P, M> RetainedPersistedDocumentHydration<P, M>
   |      - associated function or constant `decode_pack_from_source` not found for this type parameter
...
34 |             None => P::decode_pack_from_source(pack, &Default::default()),
   |                        ^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `P`
```
