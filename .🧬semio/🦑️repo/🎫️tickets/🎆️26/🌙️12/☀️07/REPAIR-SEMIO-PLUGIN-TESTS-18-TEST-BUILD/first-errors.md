# 🩹 First Errors of `semio-plugin-tests-18` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T19:15:06Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-instance-typed-ops -p semio-plugin-instance-children -p semio-plugin-instance-members -p semio-plugin-retained-command -p semio-plugin-retained-command-operation -p semio-plugin-retained-work -p semio-plugin-retained-command-tests -p semio-plugin-tests-17 -p semio-plugin-tests-19 -p semio-plugin-tests-07 -p semio-plugin-tests-10 -p semio-plugin-tests-06 -p semio-plugin-tests-03 -p semio-plugin-tests-04 -p semio-plugin-tests-05 -p semio-plugin-tests-14 -p semio-plugin-tests-01 -p semio-plugin-tests-02 -p semio-plugin-tests-12 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥑️tests-18/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🔬️declarations-fixture/../../../../🧪️tests/🔬️app-declarations-fixture/🦀️.rs:560)

```text
error[E0365]: `FixtureApps` is only public within the crate, and cannot be re-exported outside
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥑️tests-18/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🔬️declarations-fixture/../../../../🧪️tests/🔬️app-declarations-fixture/🦀️.rs:560:13
    |
560 |     pub use closed_apps::FixtureApps;
    |             ^^^^^^^^^^^^^^^^^^^^^^^^ re-export of crate public `FixtureApps`
    |
    = note: consider declaring type or module `FixtureApps` with `pub`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:614)

```text
error[E0433]: cannot find module or crate `semio_plugin_decl_media` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥑️tests-18/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🔬️declarations-fixture/../../../../🧪️tests/🔬️app-declarations-fixture/🦀️.rs:548:9
    |
548 | /         semio_framework_dispatch_macros::dyn_enum_close! {
549 | |             /// 🗃️ Closed fixture app set for every declared editor and viewer surface.
550 | |             pub(crate) enum FixtureApps: PluginApp {
551 | |                 Std1AnyEditorApp(VcsArtifactApp<EditorApp<Std1AnyEditor>>),
...   |
558 | |         }
    | |_________^ use of unresolved module or unlinked crate `semio_plugin_decl_media`
    |
    = note: this error originates in the macro `__semio_dispatch_PluginApp` which comes from the expansion of the macro `semio_framework_dispatch_macros::dyn_enum_close` (in Nightly builds, run with -Z macro-backtrace for more info)
help: there is a crate or module with a similar name
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:614:54
    |
614 -     fn original_media_live_document(&self) -> Option<semio_plugin_decl_media::original_media::runtime::RawLiveDocument<'_>> { None }
614 +     fn original_media_live_document(&self) -> Option<semio_plugin_decl_app::original_media::runtime::RawLiveDocument<'_>> { None }
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:619)

```text
error[E0433]: cannot find module or crate `semio_plugin_decl_media` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥑️tests-18/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🔬️declarations-fixture/../../../../🧪️tests/🔬️app-declarations-fixture/🦀️.rs:548:9
    |
548 | /         semio_framework_dispatch_macros::dyn_enum_close! {
549 | |             /// 🗃️ Closed fixture app set for every declared editor and viewer surface.
550 | |             pub(crate) enum FixtureApps: PluginApp {
551 | |                 Std1AnyEditorApp(VcsArtifactApp<EditorApp<Std1AnyEditor>>),
...   |
558 | |         }
    | |_________^ use of unresolved module or unlinked crate `semio_plugin_decl_media`
    |
    = note: this error originates in the macro `__semio_dispatch_PluginApp` which comes from the expansion of the macro `semio_framework_dispatch_macros::dyn_enum_close` (in Nightly builds, run with -Z macro-backtrace for more info)
help: there is a crate or module with a similar name
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:619:52
    |
619 -     fn natural_source_capability(&self) -> Option<(semio_plugin_decl_media::original_media::natural_source_gate::NaturalSourceDeclaration<'static>, u32)> {
619 +     fn natural_source_capability(&self) -> Option<(semio_plugin_decl_app::original_media::natural_source_gate::NaturalSourceDeclaration<'static>, u32)> {
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:628)

```text
error[E0433]: cannot find module or crate `semio_plugin_decl_media` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥑️tests-18/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🔬️declarations-fixture/../../../../🧪️tests/🔬️app-declarations-fixture/🦀️.rs:548:9
    |
548 | /         semio_framework_dispatch_macros::dyn_enum_close! {
549 | |             /// 🗃️ Closed fixture app set for every declared editor and viewer surface.
550 | |             pub(crate) enum FixtureApps: PluginApp {
551 | |                 Std1AnyEditorApp(VcsArtifactApp<EditorApp<Std1AnyEditor>>),
...   |
558 | |         }
    | |_________^ use of unresolved module or unlinked crate `semio_plugin_decl_media`
    |
    = note: this error originates in the macro `__semio_dispatch_PluginApp` which comes from the expansion of the macro `semio_framework_dispatch_macros::dyn_enum_close` (in Nightly builds, run with -Z macro-backtrace for more info)
help: there is a crate or module with a similar name
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:628:34
    |
628 -         &mut self, _source: &mut semio_plugin_decl_media::original_media::natural_source::NaturalFileSourceGuest,
628 +         &mut self, _source: &mut semio_plugin_decl_app::original_media::natural_source::NaturalFileSourceGuest,
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:632)

```text
error[E0433]: cannot find module or crate `semio_plugin_decl_media` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥑️tests-18/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🔬️declarations-fixture/../../../../🧪️tests/🔬️app-declarations-fixture/🦀️.rs:548:9
    |
548 | /         semio_framework_dispatch_macros::dyn_enum_close! {
549 | |             /// 🗃️ Closed fixture app set for every declared editor and viewer surface.
550 | |             pub(crate) enum FixtureApps: PluginApp {
551 | |                 Std1AnyEditorApp(VcsArtifactApp<EditorApp<Std1AnyEditor>>),
...   |
558 | |         }
    | |_________^ use of unresolved module or unlinked crate `semio_plugin_decl_media`
    |
    = note: this error originates in the macro `__semio_dispatch_PluginApp` which comes from the expansion of the macro `semio_framework_dispatch_macros::dyn_enum_close` (in Nightly builds, run with -Z macro-backtrace for more info)
help: there is a crate or module with a similar name
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:632:63
    |
632 -     fn observe_original_media_commit(&mut self, _picker: &mut semio_plugin_decl_media::original_media::RawMediaPicker, _cx: &semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> { Ok(()) }
632 +     fn observe_original_media_commit(&mut self, _picker: &mut semio_plugin_decl_app::original_media::RawMediaPicker, _cx: &semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> { Ok(()) }
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:634)

```text
error[E0433]: cannot find module or crate `semio_plugin_decl_media` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥑️tests-18/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🔬️declarations-fixture/../../../../🧪️tests/🔬️app-declarations-fixture/🦀️.rs:548:9
    |
548 | /         semio_framework_dispatch_macros::dyn_enum_close! {
549 | |             /// 🗃️ Closed fixture app set for every declared editor and viewer surface.
550 | |             pub(crate) enum FixtureApps: PluginApp {
551 | |                 Std1AnyEditorApp(VcsArtifactApp<EditorApp<Std1AnyEditor>>),
...   |
558 | |         }
    | |_________^ use of unresolved module or unlinked crate `semio_plugin_decl_media`
    |
    = note: this error originates in the macro `__semio_dispatch_PluginApp` which comes from the expansion of the macro `semio_framework_dispatch_macros::dyn_enum_close` (in Nightly builds, run with -Z macro-backtrace for more info)
help: there is a crate or module with a similar name
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:634:69
    |
634 -     async fn advance_original_media_format(&mut self, _picker: &mut semio_plugin_decl_media::original_media::RawMediaPicker, _identity: &mut store::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
634 +     async fn advance_original_media_format(&mut self, _picker: &mut semio_plugin_decl_app::original_media::RawMediaPicker, _identity: &mut store::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:125)

```text
error[E0425]: cannot find type `InstanceBirth` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥑️tests-18/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🔬️declarations-fixture/../../../../🧪️tests/🔬️app-declarations-fixture/🦀️.rs:548:9
    |
548 | /         semio_framework_dispatch_macros::dyn_enum_close! {
549 | |             /// 🗃️ Closed fixture app set for every declared editor and viewer surface.
550 | |             pub(crate) enum FixtureApps: PluginApp {
551 | |                 Std1AnyEditorApp(VcsArtifactApp<EditorApp<Std1AnyEditor>>),
...   |
558 | |         }
    | |_________^ not found in this scope
    |
    = note: this error originates in the macro `__semio_dispatch_PluginApp` which comes from the expansion of the macro `semio_framework_dispatch_macros::dyn_enum_close` (in Nightly builds, run with -Z macro-backtrace for more info)
help: consider importing this struct
    |
511 +         use semio_plugin_reactor_app::InstanceBirth;
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:161)

```text
error[E0425]: cannot find type `ToolOwnerWitness` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥑️tests-18/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🔬️declarations-fixture/../../../../🧪️tests/🔬️app-declarations-fixture/🦀️.rs:548:9
    |
548 | /         semio_framework_dispatch_macros::dyn_enum_close! {
549 | |             /// 🗃️ Closed fixture app set for every declared editor and viewer surface.
550 | |             pub(crate) enum FixtureApps: PluginApp {
551 | |                 Std1AnyEditorApp(VcsArtifactApp<EditorApp<Std1AnyEditor>>),
...   |
558 | |         }
    | |_________^ not found in this scope
    |
    = note: this error originates in the macro `__semio_dispatch_PluginApp` which comes from the expansion of the macro `semio_framework_dispatch_macros::dyn_enum_close` (in Nightly builds, run with -Z macro-backtrace for more info)
```
