# 🩹 First Errors of `semio-plugin-tests-13` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T19:22:00Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2 -p semio-plugin-tests-09 -p semio-plugin-tests-20 -p semio-plugin-tests-07-3 -p semio-plugin-tests-05-3 -p semio-plugin-child -p semio-plugin-instance-ladders -p semio-plugin-window-kits`

## Error 1 (./🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/📦️packages/🦀️rust/../../../../🧪️tests/🔬️tool-run-part-1/🧰️read-only-support/🦀️.rs:4)

```text
error[E0599]: no method named `render` found for mutable reference `&mut VcsArtifactApp<ToyRunApp>` in the current scope
   --> ./🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/📦️packages/🦀️rust/../../../../🧪️tests/🔬️tool-run-part-1/🧰️read-only-support/🦀️.rs:4:107
    |
  4 | ...maximum_turns(){if let Some(tree)=app.render(body_key,None,&view,caller.context).await.unwrap_or_else(|fault|panic!("render {bod...
    |                                          ^^^^^^ this is an associated function, not a method
    |
    = note: found the following associated functions; to be used as methods, functions must have a `self` parameter
note: the candidate is defined in the trait `ArtifactApp`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs:603:5
    |
603 |     async fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> UiAssemblyResult<ComponentTree>;
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: items from traits can only be used if the trait is in scope
help: there is a method `render_ctx` with a similar name, but with different arguments
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📥️staging/🏗️ctx-builders/🦀️.rs:29:5
    |
 29 |     pub fn render_ctx(&mut self) -> RenderCtx<'_, A, M, InstanceExtensions> {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p65def8/z/read_only_run-018129b7cb499e8b.long-type-10696254179554945513.txt'
    = note: consider using `--verbose` to print the full type name to the console
help: use associated function syntax instead
    |
  4 -     for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns(){if let Some(tree)=app.render(body_key,None,&view,caller.context).await.unwrap_or_else(|fault|panic!("render {body_key}: {fault:?}")){return semio_plugin_testing_instance_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|error|panic!("project {body_key}: {error}"))}}
  4 +     for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns(){if let Some(tree)=semio_plugin_instance_app::VcsArtifactApp<semio_plugin_tests_06::tool_run_support_1::ToyRunApp>::render(body_key, None, &view, caller.context).await.unwrap_or_else(|fault|panic!("render {body_key}: {fault:?}")){return semio_plugin_testing_instance_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|error|panic!("project {body_key}: {error}"))}}
    |
help: trait `PluginApp` which provides `render` is implemented but not in scope; perhaps you want to import it
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/🧪️tests/🔬️read-only/🦀️.rs:2:1
    |
  2 + use semio_plugin_reactor_app::PluginApp;
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🔌️integration-seams/🦀️.rs:22)

```text
error[E0425]: cannot find function `observe_and_retire_fixture_tree` in module `artifact_app_laws`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🔌️integration-seams/🦀️.rs:22:36
   |
22 |     let scene = artifact_app_laws::observe_and_retire_fixture_tree(tree, |root| {
   |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🔌️integration-seams/🦀️.rs:24)

```text
error[E0425]: cannot find function `built_surface_scene` in module `artifact_app_laws`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🔌️integration-seams/🦀️.rs:24:28
   |
24 |         artifact_app_laws::built_surface_scene::<World3dScene>(surface).expect("the scene surface assembles")
   |                            ^^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
   |
help: consider importing this function
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🦀️.rs:3:1
   |
 3 + use semio_plugin_testing_instance_laws::built_surface_scene;
   |
help: if you import `built_surface_scene`, refer to it directly
   |
24 -         artifact_app_laws::built_surface_scene::<World3dScene>(surface).expect("the scene surface assembles")
24 +         built_surface_scene::<World3dScene>(surface).expect("the scene surface assembles")
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🔌️integration-seams/🦀️.rs:144)

```text
error[E0425]: cannot find function `project_and_retire_fixture_tree` in module `artifact_app_laws`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🔌️integration-seams/🦀️.rs:144:24
    |
144 |     artifact_app_laws::project_and_retire_fixture_tree(tree).expect("project the unrelated window");
    |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
    |
help: consider importing this function
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🦀️.rs:3:1
    |
  3 + use semio_plugin_testing_instance_laws::project_and_retire_fixture_tree;
    |
help: if you import `project_and_retire_fixture_tree`, refer to it directly
    |
144 -     artifact_app_laws::project_and_retire_fixture_tree(tree).expect("project the unrelated window");
144 +     project_and_retire_fixture_tree(tree).expect("project the unrelated window");
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🪟️trace-requests-and-window-config/🦀️.rs:61)

```text
error[E0425]: cannot find function `observe_and_retire_fixture_tree` in module `artifact_app_laws`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🪟️trace-requests-and-window-config/🦀️.rs:61:36
   |
61 |     let scene = artifact_app_laws::observe_and_retire_fixture_tree(tree, |root| {
   |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🪟️trace-requests-and-window-config/🦀️.rs:63)

```text
error[E0425]: cannot find function `built_surface_scene` in module `artifact_app_laws`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🪟️trace-requests-and-window-config/🦀️.rs:63:28
   |
63 |         artifact_app_laws::built_surface_scene::<Board2dScene>(surface).expect("the board scene surface assembles")
   |                            ^^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
   |
help: consider importing this function
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🦀️.rs:3:1
   |
 3 + use semio_plugin_testing_instance_laws::built_surface_scene;
   |
help: if you import `built_surface_scene`, refer to it directly
   |
63 -         artifact_app_laws::built_surface_scene::<Board2dScene>(surface).expect("the board scene surface assembles")
63 +         built_surface_scene::<Board2dScene>(surface).expect("the board scene surface assembles")
   |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🪟️trace-requests-and-window-config/🦀️.rs:223)

```text
error[E0433]: cannot find `app_testing` in `crate`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🪟️trace-requests-and-window-config/🦀️.rs:223:52
    |
223 |     assert!(mounted.acknowledge_result_page(crate::app_testing::artifact_app_laws::close_fixture_result_page(&mut page,crate::app_t...
    |                                                    ^^^^^^^^^^^ could not find `app_testing` in the crate root
    |
help: consider importing one of these modules
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🦀️.rs:3:1
    |
  3 + use crate::job_tool_run_host_1::artifact_app_laws;
    |
  3 + use semio_plugin_testing_laws::artifact_app_laws;
    |
help: if you import `artifact_app_laws`, refer to it directly
    |
223 -     assert!(mounted.acknowledge_result_page(crate::app_testing::artifact_app_laws::close_fixture_result_page(&mut page,crate::app_testing::artifact_app_laws::fixture_mounted_policy().close)).expect("exact ACK"));
223 +     assert!(mounted.acknowledge_result_page(artifact_app_laws::close_fixture_result_page(&mut page,crate::app_testing::artifact_app_laws::fixture_mounted_policy().close)).expect("exact ACK"));
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🪟️trace-requests-and-window-config/🦀️.rs:223)

```text
error[E0433]: cannot find `app_testing` in `crate`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🪟️trace-requests-and-window-config/🦀️.rs:223:127
    |
223 | ...xture_result_page(&mut page,crate::app_testing::artifact_app_laws::fixture_mounted_policy().close)).expect("exact ACK"));
    |                                       ^^^^^^^^^^^ could not find `app_testing` in the crate root
    |
help: consider importing one of these modules
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🦀️.rs:3:1
    |
  3 + use crate::job_tool_run_host_1::artifact_app_laws;
    |
  3 + use semio_plugin_testing_laws::artifact_app_laws;
    |
help: if you import `artifact_app_laws`, refer to it directly
    |
223 -     assert!(mounted.acknowledge_result_page(crate::app_testing::artifact_app_laws::close_fixture_result_page(&mut page,crate::app_testing::artifact_app_laws::fixture_mounted_policy().close)).expect("exact ACK"));
223 +     assert!(mounted.acknowledge_result_page(crate::app_testing::artifact_app_laws::close_fixture_result_page(&mut page,artifact_app_laws::fixture_mounted_policy().close)).expect("exact ACK"));
    |
```
