# 🩹 First Errors of `semio-os-directory-schema` (tests)

Workspace `Cargo.toml`, revision `tree-20261227T1200`, checked on g1-m20 at 2026-12-27T19:29:01Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-store-cursor -p semio-os-store-test-support -p semio-os-store-canonical-json -p semio-os-store-operation-wire -p semio-os-store-document -p semio-os-store-child -p semio-os-store-ephemeral -p semio-os-inference -p semio-os-directory -p semio-os-directory-client -p semio-os-directory-client-tests -p semio-os-directory-binary -p semio-os-directory-access-policy -p semio-os-directory-tests-1 -p semio-os-directory-tests-2 -p semio-os-directory-browser-actor -p semio-os-directory-check-in -p semio-os-directory-schema -p semio-os-playbook-contract -p semio-framework-artifact-playbook-playbook -p semio-framework-artifact-playbook-flow -p semio-os-spr-cli -p semio-os-command -p semio-os-command-tests`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/📇️native-plugin-roster/🦀️.rs:96)

```text
error: couldn't read `🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/📇️native-plugin-roster/🔣️.json`: No such file or directory (os error 2)
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/📇️native-plugin-roster/🦀️.rs:96:21
   |
96 |         let bytes = include_bytes!("🔣️.json");
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: there is a file with the same name in a different directory
   |
96 -         let bytes = include_bytes!("🔣️.json");
96 +         let bytes = include_bytes!("../🔣\u{fe0f}.json");
   |
```
