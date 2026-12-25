# 🩹 First Errors of `semio-plugin-tests-09` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T11:01:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-tests-mounted-fixtures -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2 -p semio-plugin-tests-09`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-5/../../../../../🧪️tests/🔬️tool-run-part-2/🦀️.rs:44)

```text
error[E0593]: function is expected to take 2 arguments, but it takes 3 arguments
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-5/../../../../../🧪️tests/🔬️tool-run-part-2/🦀️.rs:44:287
   |
44 |  semio_plugin_retained_command_operation::typed_operation::test_original_mounted_child_frontier::<ToyRunApp>(||vec![SetCount{value:17}.into(),SetLabel{value:"original child metadata 🧵\0".repeat(8192)}.into()],grant,semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(),semio_plugin_testing_laws::artifact_app_laws::close_fixture_result_page);
   |  ----------------------------------------------------------------------------------------------------------- required by a bound introduced by this call                                                                                                                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected function that takes 2 arguments
   |
note: required by a bound in `semio_plugin_retained_command_operation::typed_operation::test_original_mounted_child_frontier`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🧱️owner/../../🪟️mounted/♻️frontier/🦀️.rs:287:0
```
