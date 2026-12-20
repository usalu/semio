# 🩹 First Errors of `semio-plugin-tests-01` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T1200`, checked on g1-m03 at 2026-12-19T22:49:26Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-07 -p semio-plugin-tests-10 -p semio-plugin-tests-06 -p semio-plugin-tests-03 -p semio-plugin-tests-04 -p semio-plugin-tests-05 -p semio-plugin-tests-14 -p semio-plugin-tests-01 -p semio-plugin-tests-02 -p semio-plugin-tests-12 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-tests-mounted-fixtures -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍎️tests-01/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/🧵️retained-command/../../../../🧪️tests/🔬️app-typed-command-full-operation/🦀️.rs:3)

```text
error[E0432]: unresolved import `semio_plugin_decl_tool_records`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍎️tests-01/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/🧵️retained-command/../../../../🧪️tests/🔬️app-typed-command-full-operation/🦀️.rs:3:9
  |
3 |     use semio_plugin_decl_tool_records::TYPED_OPERATION_FAULT_BYTES;
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_decl_tool_records`
  |
help: there is a crate or module with a similar name
  |
3 -     use semio_plugin_decl_tool_records::TYPED_OPERATION_FAULT_BYTES;
3 +     use semio_plugin_decl_views::TYPED_OPERATION_FAULT_BYTES;
  |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍎️tests-01/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/🧵️retained-command/../../../../🧪️tests/🔬️app-typed-command-full-operation/🌐️neutral-hostile-rows/🦀️.rs:6)

```text
error[E0432]: unresolved import `semio_plugin_decl_tool_records`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍎️tests-01/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/🧵️retained-command/../../../../🧪️tests/🔬️app-typed-command-full-operation/🌐️neutral-hostile-rows/🦀️.rs:6:5
  |
6 | use semio_plugin_decl_tool_records::ArtifactBoundedToolFault;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_decl_tool_records`
  |
help: there is a crate or module with a similar name
  |
6 - use semio_plugin_decl_tool_records::ArtifactBoundedToolFault;
6 + use semio_plugin_decl_views::ArtifactBoundedToolFault;
  |
```
