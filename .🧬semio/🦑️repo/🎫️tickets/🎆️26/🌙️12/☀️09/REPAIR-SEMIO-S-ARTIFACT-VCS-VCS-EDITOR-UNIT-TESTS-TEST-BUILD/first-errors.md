# 🩹 First Errors of `semio-s-artifact-vcs-vcs-editor-unit-tests` (tests)

Workspace `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T07:05:25Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.toml --jobs 1 -p semio-s-artifact-vcs-vcs-v1 -p semio-s-artifact-vcs-vcs-editor -p semio-s-artifact-vcs-vcs-editor-unit-tests -p semio-s-artifact-vcs-vcs-viewer -p semio-s-artifact-vcs-vcs-inferences -p semio-s-artifact-vcs-vcs-schema -p semio-s-artifact-vcs-vcs-tests -p semio-s-artifact-vcs-vcs-mutations -p semio-s-artifact-vcs-vcs`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:604)

```text
error[E0425]: cannot find function `close_with_self_funded_context` in crate `semio_framework_job`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:604:41
    |
604 | ...   let step = semio_framework_job::close_with_self_funded_context(grant, |cx| work.close_step(cx)).expect("original fixture clos...
    |                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `semio_framework_job`
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:108)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:108:23
    |
108 | ...et settled = semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut instance.0, admitted).await.expect("frame...
    |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^--------------------------- argument #3 of type `&mut StepContext<'_>` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/📦️packages/🦀️rust/../../🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs:146:14
    |
146 | pub async fn settle_framework_reserved_admission<A:semio_plugin_decl_app::ArtifactApp,M:store::ReferenceSpaceMember+store::MemberFa...
    |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
    |
108 |         let settled = semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut instance.0, admitted, /* &mut StepContext<'_> */).await.expect("framework reserved admission");
    |                                                                                                                     ++++++++++++++++++++++++++++
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:208)

```text
error[E0277]: the trait bound `semio_s_artifact_vcs_vcs_editor::VcsSnapshot: serde::Serialize` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:208:42
     |
 208 |         let text = serde_json::to_string(&next).expect("serialize snapshot");
     |                    --------------------- ^^^^^ the trait `semio_ui_locale::Serialize` is not implemented for `semio_s_artifact_vcs_vcs_editor::VcsSnapshot`
     |                    |
     |                    required by a bound introduced by this call
     |
     = note: for local types consider adding `#[derive(serde::Serialize)]` to your `semio_s_artifact_vcs_vcs_editor::VcsSnapshot` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `semio_ui_locale::Serialize`:
               &'a T
               &'a mut T
               ()
               (T,)
               (T0, T1)
               (T0, T1, T2)
               (T0, T1, T2, T3)
               (T0, T1, T2, T3, T4)
             and 882 others
note: required by a bound in `serde_json::to_string`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/ser.rs:2247:17
     |
2245 | pub fn to_string<T>(value: &T) -> Result<String>
     |        --------- required by a bound in this function
2246 | where
2247 |     T: ?Sized + Serialize,
     |                 ^^^^^^^^^ required by this bound in `to_string`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-vcs-vcs-editor-unit-tests/be5c4f4bd238c3da/out/semio_s_artifact_vcs_vcs_editor_unit_tests-be5c4f4bd238c3da.long-type-18058214227892439399.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:444)

```text
error[E0599]: no associated function or constant named `reference_birth` found for struct `semio_s_artifact_vcs_vcs_editor::editor::vcs::VcsPlayApp` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:444:32
    |
444 | ...pp::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    |        ^^^^^^^^^^^^^^^ associated function or constant not found in `semio_s_artifact_vcs_vcs_editor::editor::vcs::VcsPlayApp`
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `ArtifactEditor` which provides `reference_birth` is implemented but not in scope; perhaps you want to import it
    |
  1 + use semio_plugin::ArtifactEditor;
    |
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:451)

```text
error[E0599]: no method named `execution_contract` found for struct `semio_s_artifact_vcs_vcs_editor::editor::vcs::VcsBoundedCommandJobFactory` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:451:24
    |
451 |     assert_eq!(factory.execution_contract(), ToolExecutionContract::bounded_first_step(8_192, 32, 32, 16_384, 7_500));
    |                        ^^^^^^^^^^^^^^^^^^ method not found in `semio_s_artifact_vcs_vcs_editor::editor::vcs::VcsBoundedCommandJobFactory`
    |
   ::: 🧰️framework/🔨️modules/🎯️action-bus/📦️packages/🦀️rust/../../🦀️.rs:431:8
    |
431 |     fn execution_contract(&self) -> ToolExecutionContract;
    |        ------------------ the method is available for `semio_s_artifact_vcs_vcs_editor::editor::vcs::VcsBoundedCommandJobFactory` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `ToolJobFactory` which provides `execution_contract` is implemented but not in scope; perhaps you want to import it
    |
  1 + use semio_plugin::ToolJobFactory;
    |
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:452)

```text
error[E0599]: no associated function or constant named `command_from_action` found for struct `semio_s_artifact_vcs_vcs_editor::editor::vcs::VcsPlayApp` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:452:25
    |
452 |     assert!(VcsPlayApp::command_from_action("changeNotes", Some((action_args([("value", "v".repeat(maximum + additional))])).clone(...
    |                         ^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `semio_s_artifact_vcs_vcs_editor::editor::vcs::VcsPlayApp`
    |
    = help: items from traits can only be used if the trait is in scope
help: there is an associated function `command_id` with a similar name
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/📦️packages/🦀️rust/../../✏️artifact-editor-trait/🦀️.rs:381:5
    |
381 |     fn command_id(_command: &Self::Command) -> &'static str {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: trait `ArtifactEditor` which provides `command_from_action` is implemented but not in scope; perhaps you want to import it
    |
  1 + use semio_plugin::ArtifactEditor;
    |
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:514)

```text
error[E0599]: no associated function or constant named `command_from_action` found for struct `semio_s_artifact_vcs_vcs_editor::editor::vcs::VcsPlayApp` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:514:32
    |
514 |         assert_eq!(VcsPlayApp::command_from_action(id, Some((args).clone()), None).expect("declared action bridge").command_id(), id);
    |                                ^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `semio_s_artifact_vcs_vcs_editor::editor::vcs::VcsPlayApp`
    |
    = help: items from traits can only be used if the trait is in scope
help: there is an associated function `command_id` with a similar name
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/📦️packages/🦀️rust/../../✏️artifact-editor-trait/🦀️.rs:381:5
    |
381 |     fn command_id(_command: &Self::Command) -> &'static str {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: trait `ArtifactEditor` which provides `command_from_action` is implemented but not in scope; perhaps you want to import it
    |
  1 + use semio_plugin::ArtifactEditor;
    |
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:516)

```text
error[E0599]: no associated function or constant named `command_from_action` found for struct `semio_s_artifact_vcs_vcs_editor::editor::vcs::VcsPlayApp` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:516:25
    |
516 |     assert!(VcsPlayApp::command_from_action("unknown", None, None).is_err());
    |                         ^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `semio_s_artifact_vcs_vcs_editor::editor::vcs::VcsPlayApp`
    |
    = help: items from traits can only be used if the trait is in scope
help: there is an associated function `command_id` with a similar name
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/📦️packages/🦀️rust/../../✏️artifact-editor-trait/🦀️.rs:381:5
    |
381 |     fn command_id(_command: &Self::Command) -> &'static str {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: trait `ArtifactEditor` which provides `command_from_action` is implemented but not in scope; perhaps you want to import it
    |
  1 + use semio_plugin::ArtifactEditor;
    |
```
