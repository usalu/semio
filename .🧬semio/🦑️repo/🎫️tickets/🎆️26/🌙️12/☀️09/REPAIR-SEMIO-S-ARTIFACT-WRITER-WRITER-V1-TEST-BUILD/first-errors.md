# 🩹 First Errors of `semio-s-artifact-writer-writer-v1` (tests)

Workspace `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T00:49:29Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.toml --jobs 1 -p semio-s-artifact-writer-writer-v1 -p semio-s-artifact-writer-writer-typing-fold -p semio-s-artifact-writer-writer-editor -p semio-s-artifact-writer-writer-operations -p semio-s-artifact-writer-writer-tests-2 -p semio-s-artifact-writer-writer-inferences -p semio-s-artifact-writer-writer-schema -p semio-s-artifact-writer-writer-tests -p semio-s-artifact-writer-writer-rename-writer -p semio-s-artifact-writer-writer`

## Error 1 (🏅️standards/🔖️1/📦️packages/🦀️rust/./././././././../../🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🎚️config/🧪️tests/🔬️window-state/🦀️.rs:79)

```text
error[E0308]: mismatched types
   --> 🏅️standards/🔖️1/📦️packages/🦀️rust/./././././././../../🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🎚️config/🧪️tests/🔬️window-state/🦀️.rs:79:144
    |
 79 | ...and, &ActionMeta { view_state: Some(context.clone()), ..artifact_app_laws::meta("writer-window-state") }, semio_plugin::MountedO...
    |                                   ---- ^^^^^^^^^^^^^^^ expected `Arc<ViewModel>`, found `ViewModel`
    |                                   |
    |                                   arguments to this enum variant are incorrect
    |
    = note: expected struct `SharedAllocation<ViewModel>`
               found struct `ViewModel`
help: the type constructed contains `ViewModel` due to the type of the argument passed
   --> 🏅️standards/🔖️1/📦️packages/🦀️rust/./././././././../../🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🎚️config/🧪️tests/🔬️window-state/🦀️.rs:79:139
    |
 79 | ...mand, &ActionMeta { view_state: Some(context.clone()), ..artifact_app_laws::meta("writer-window-state") }, semio_plugin::Mounted...
    |                                    ^^^^^---------------^
    |                                         |
    |                                         this argument influences the type of `Some`
note: tuple variant defined here
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/option.rs:606:5
    |
606 |     Some(#[stable(feature = "rust1", since = "1.0.0")] T),
    |     ^^^^
help: call `Into::into` on this expression to convert `ViewModel` into `SharedAllocation<ViewModel>`
    |
 79 |                         semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut *app, &command, &ActionMeta { view_state: Some(context.clone().into()), ..artifact_app_laws::meta("writer-window-state") }, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.map_err(|error| format!("{error:?}"))?;
    |                                                                                                                                                               +++++++
```

## Error 2 (🏅️standards/🔖️1/📦️packages/🦀️rust/./././././././../../🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🎚️config/🧪️tests/🔬️window-state/🦀️.rs:82)

```text
error[E0308]: mismatched types
   --> 🏅️standards/🔖️1/📦️packages/🦀️rust/./././././././../../🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🎚️config/🧪️tests/🔬️window-state/🦀️.rs:82:192
    |
 82 | ...t {}), &ActionMeta { view_state: Some(left.clone()), ..artifact_app_laws::meta("writer-window-state") }, semio_plugin::MountedOw...
    |                                     ---- ^^^^^^^^^^^^ expected `Arc<ViewModel>`, found `ViewModel`
    |                                     |
    |                                     arguments to this enum variant are incorrect
    |
    = note: expected struct `SharedAllocation<ViewModel>`
               found struct `ViewModel`
help: the type constructed contains `ViewModel` due to the type of the argument passed
   --> 🏅️standards/🔖️1/📦️packages/🦀️rust/./././././././../../🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🎚️config/🧪️tests/🔬️window-state/🦀️.rs:82:187
    |
 82 | ...t {}), &ActionMeta { view_state: Some(left.clone()), ..artifact_app_laws::meta("writer-window-state") }, semio_plugin::MountedOw...
    |                                     ^^^^^------------^
    |                                          |
    |                                          this argument influences the type of `Some`
note: tuple variant defined here
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/option.rs:606:5
    |
606 |     Some(#[stable(feature = "rust1", since = "1.0.0")] T),
    |     ^^^^
help: call `Into::into` on this expression to convert `ViewModel` into `SharedAllocation<ViewModel>`
    |
 82 |                     semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut *app, &WriterCommand::LintDocument(lint_document::LintDocument {}), &ActionMeta { view_state: Some(left.clone().into()), ..artifact_app_laws::meta("writer-window-state") }, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.map_err(|error| format!("{error:?}"))?;
    |                                                                                                                                                                                                            +++++++
```

## Error 3 (🏅️standards/🔖️1/📦️packages/🦀️rust/./././././././../../🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🎚️config/🧪️tests/🔬️window-state/🦀️.rs:132)

```text
error[E0599]: no method named `load_window_config_pack` found for struct `Box<VcsArtifactApp<EditorApp<WriterPlayApp>, SemioMembers>>` in the current scope
   --> 🏅️standards/🔖️1/📦️packages/🦀️rust/./././././././../../🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🎚️config/🧪️tests/🔬️window-state/🦀️.rs:132:34
    |
132 |                         reopened.load_window_config_pack(pack).await.map_err(|error| format!("{error:?}"))?;
    |                                  ^^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p8425c/debug/build/semio-s-artifact-writer-writer-v1/22576f48b0c4fb4f/out/semio_s_artifact_writer_writer_v1-22576f48b0c4fb4f.long-type-3226537262873305694.txt'
    = note: consider using `--verbose` to print the full type name to the console
help: there is a method `load_config_pack` with a similar name
    |
132 -                         reopened.load_window_config_pack(pack).await.map_err(|error| format!("{error:?}"))?;
132 +                         reopened.load_config_pack(pack).await.map_err(|error| format!("{error:?}"))?;
    |
```
