# 🩹 First Errors of `semio-s-artifact-sequence-sequence` (tests)

Workspace `✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T08:45:43Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/Cargo.toml --jobs 1 -p semio-s-artifact-sequence-sequence-v1 -p semio-s-artifact-sequence-sequence-editor -p semio-s-artifact-sequence-sequence-inferences -p semio-s-artifact-sequence-sequence-tests -p semio-s-artifact-sequence-sequence-schema -p semio-s-artifact-sequence-sequence`

## Error 1 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🕸️node-graph/🧪️tests/🧪️history/🦀️.rs:25)

```text
error[E0433]: cannot find `node_drag_history` in `app`
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🕸️node-graph/🧪️tests/🧪️history/🦀️.rs:25:24
   |
25 |     semio_plugin::app::node_drag_history::assert_node_drag_edits_replay_like_a_fresh_fold("sequence", STDIO_SEMIOFLOW_DOCUMENT_SCHEM...
   |                        ^^^^^^^^^^^^^^^^^ could not find `node_drag_history` in `app`
```

## Error 2 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:62)

```text
error[E0061]: this method takes 5 arguments but 4 arguments were supplied
   --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:62:13
    |
 62 |         app.register_child("content", child_id, dialect, member).await.expect("register Sequence content child");
    |             ^^^^^^^^^^^^^^-------------------------------------- argument #5 of type `&mut EntityIdentityAuthority<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📦️packages/🦀️rust/../../📥️staging/🧬️composer-api/🦀️.rs:312:18
    |
312 |     pub async fn register_child(&mut self, slot: impl Into<String>, child_id: impl Into<String>, dialect: ArtifactDialect, mut memb...
    |                  ^^^^^^^^^^^^^^
help: provide the argument
    |
 62 |         app.register_child("content", child_id, dialect, member, /* &mut EntityIdentityAuthority<'_> */).await.expect("register Sequence content child");
    |                                                                ++++++++++++++++++++++++++++++++++++++++
```

## Error 3 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:114)

```text
error[E0599]: no method named `document_pack_bytes` found for reference `&SemioMembers` in the current scope
   --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:114:98
    |
114 | ...   let bytes = app.child_store("content", &child_id).await.expect("Sequence content child").document_pack_bytes().await.expect("...
    |                                                                                                ^^^^^^^^^^^^^^^^^^^
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `ReferenceSpaceMember` which provides `document_pack_bytes` is implemented but not in scope; perhaps you want to import it
    |
  4 +     use crate::dsl::ReferenceSpaceMember;
    |
help: there is a method `document_id` with a similar name
    |
114 -         let bytes = app.child_store("content", &child_id).await.expect("Sequence content child").document_pack_bytes().await.expect("Sequence content child pack");
114 +         let bytes = app.child_store("content", &child_id).await.expect("Sequence content child").document_id().await.expect("Sequence content child pack");
    |
```

## Error 4 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:190)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
   --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:190:9
    |
190 |         semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted).await.expect("interactionSelect ...
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^---------------------- argument #3 of type `&mut StepContext<'_>` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/📦️packages/🦀️rust/../../🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs:146:14
    |
146 | pub async fn settle_framework_reserved_admission<A:semio_plugin_decl_app::ArtifactApp,M:store::ReferenceSpaceMember+store::MemberFa...
    |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
    |
190 |         semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, /* &mut StepContext<'_> */).await.expect("interactionSelect admission settles");
    |                                                                                                  ++++++++++++++++++++++++++++
```

## Error 5 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:128)

```text
error[E0308]: mismatched types
   --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:128:30
    |
128 |               view_state: Some(ViewModel {
    |  _________________________----_^
    | |                         |
    | |                         arguments to this enum variant are incorrect
129 | |                 window_id: Some(window.id.clone()),
130 | |                 active_window_kind_id: Some(window.window_kind_id.clone()),
131 | |                 window_instances: vec![window],
132 | |                 ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
133 | |             }),
    | |_____________^ expected `Arc<ViewModel>`, found `ViewModel`
    |
    = note: expected struct `SharedAllocation<ViewModel>`
               found struct `ViewModel`
help: the type constructed contains `semio_framework::ViewModel` due to the type of the argument passed
   --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:128:25
    |
128 |                view_state: Some(ViewModel {
    |   _________________________^    -
    |  |______________________________|
129 | ||                 window_id: Some(window.id.clone()),
130 | ||                 active_window_kind_id: Some(window.window_kind_id.clone()),
131 | ||                 window_instances: vec![window],
132 | ||                 ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
133 | ||             }),
    | ||_____________-^
    | |______________|
    |                this argument influences the type of `Some`
note: tuple variant defined here
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/option.rs:606:5
    |
606 |     Some(#[stable(feature = "rust1", since = "1.0.0")] T),
    |     ^^^^
help: call `Into::into` on this expression to convert `semio_framework::ViewModel` into `SharedAllocation<semio_framework::ViewModel>`
    |
133 |             }.into()),
    |              +++++++
```

## Error 6 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:277)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
   --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:277:5
    |
277 |     semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut instance_a.0, admitted).await.expect("a's checkpoint ...
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^----------------------------- argument #3 of type `&mut StepContext<'_>` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/📦️packages/🦀️rust/../../🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs:146:14
    |
146 | pub async fn settle_framework_reserved_admission<A:semio_plugin_decl_app::ArtifactApp,M:store::ReferenceSpaceMember+store::MemberFa...
    |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
    |
277 |     semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut instance_a.0, admitted, /* &mut StepContext<'_> */).await.expect("a's checkpoint commit settles");
    |                                                                                                     ++++++++++++++++++++++++++++
```

## Error 7 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:339)

```text
error[E0599]: no associated function or constant named `io` found for struct `SequencePlayApp` in the current scope
   --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:339:34
    |
339 |     let ports = SequencePlayApp::io().expect("io").all_ports().await;
    |                                  ^^ associated function or constant not found in `SequencePlayApp`
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `ArtifactEditor` which provides `io` is implemented but not in scope; perhaps you want to import it
    |
  1 + use semio_plugin::ArtifactEditor;
    |
help: there is a method `into` with a similar name
    |
339 |     let ports = SequencePlayApp::into().expect("io").all_ports().await;
    |                                   ++
```

## Error 8 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:560)

```text
error[E0599]: no method named `set_selection` found for struct `DagHost` in the current scope
   --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:560:14
    |
560 |     host.dag.set_selection(&["step-1".into()]);
    |              ^^^^^^^^^^^^^ method not found in `DagHost`
    |
help: one of the expressions' fields has a method of the same name
    |
560 |     host.dag.graph.set_selection(&["step-1".into()]);
    |              ++++++
```
