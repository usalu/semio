# Rust declaration ae drift — 20:00 UTC

All three declarations are in ae/06. Each full prior live base was reconstructed in memory and matched the pinned SHA by reverting only the two newer panel-owner arguments. The proposals retain those new owner-bearing signatures, ae’s refusal/history hooks, and the original paged-file editor method required by the existing caller and energy override.

## `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`

Plan ae prior live SHA-256 `cf2c044e8e3a7557e76d12ef6d52e78a8f1a952cff45803b4633bf8fc20e54dc`; current live SHA-256 `3fe19831aa1e2b75907f54c8687b83509315d1eb1e81e5764da4a037db14f373`; plan ae proposed SHA-256 `c85e67fbe7b24c4a8c6d7f7602219e160989373f172da9ed2f49c2413470db4e`; current NEXT SHA-256 `04936bcf181137a99b2376d8b0eeaa3b117475f94d0a00c56bce06833fe8be7b`; new proposed SHA-256 `0bf3d57bb36ee733e6c75b807a921a9ca3e90df3ad80060a5249efafbe839a70`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs
@@ -124,6 +124,12 @@
 
     /// 📬️ Acknowledges the named panel debt after its scope enters the host outbox.
     fn take_mounted_ui_refresh_panel(_owner: &ArtifactInstanceOperationOwnerHandle, _instance_id: u32, _panel_body: &'static str) -> bool { false }
+
+    /// 🫥️ A mounted tool request is retired before a job was built from it, cancelled or refused: no work object will report it.
+    fn tool_job_unbuilt(_owner: &ArtifactInstanceOperationOwnerHandle, _command: &Self::Command, _instance_id: u32) {}
+
+    /// 🙅️ The dispatch of an action ended in a failure.
+    fn mounted_action_refused(_owner: &ArtifactInstanceOperationOwnerHandle, _action: &str, _instance_id: u32) {}
 
     /// 📏️ Quotes a pending preparation step that needs a later original grant.
     fn mounted_job_preparation_retry_demand(_operation: AppRenderOperationContext, _snapshot: &Self::Snapshot) -> Option<semio_framework_value::RetirementDemand> { None }
@@ -542,6 +548,12 @@
     fn tool_intent_kinds(_tool: &str) -> &'static [&'static str] {
         &[]
     }
+    /// 🪧️ The app's own name of one edit's history row or of one operation's row below it, in every locale: `command` is the
+    /// registry label of the verb that authored the edit (none for an operation's row), `forwards` the row's operations, `inverse` their recorded inverse, `snapshot` the current document.
+    /// `None` (the default) keeps the framework's naming.
+    fn history_edit_label(_snapshot: &Self::Snapshot, _command: Option<&LocalizedLabel>, _forwards: &[&Self::Mutation], _inverse: &[&Self::Mutation]) -> Option<LocalizedLabel> {
+        None
+    }
     /// 📢️ The localized notice of every fault code this app's guest refuses with (design §20.12): `(code, label)`, the code
     /// `<app>.<area>.<name>`, the label complete in every locale × terminology with `{name}` placeholders filled from
     /// `Fault.params`. Stamped into `AppDefinition::fault_notices` at registration (validated there) and resolved by both
```

## `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs`

Plan ae prior live SHA-256 `bb88f09ba7ad4c2f3621fa4450234a6a1d8c808ef201e471a85ee76061d2cd3a`; current live SHA-256 `1c59157564d9ca6ed3dcdfc6b8201ae00404120693e301a6459b7241af90a8b0`; plan ae proposed SHA-256 `a171bdc7b62338ede071ae45a393b4c3a3c8f1eda1c8feeb35864e623195a34b`; current NEXT SHA-256 `2e99c62786ad943ffc9843bd33470fca224b6827fde95580512f7a63cfba73aa`; new proposed SHA-256 `ac76b4cc059858ea9c1f3fdfb4a9b8bcf5528d77a205ff13ea2f4337e505338a`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs
@@ -117,6 +117,12 @@
     /// 📬️ Acknowledges the named panel debt after its scope enters the host outbox.
     fn take_mounted_ui_refresh_panel(_owner: &ArtifactInstanceOperationOwnerHandle, _instance_id: u32, _panel_body: &'static str) -> bool { false }
 
+    /// 🫥️ A mounted tool request is retired before a job was built from it, cancelled or refused: no work object will report it.
+    fn tool_job_unbuilt(_owner: &ArtifactInstanceOperationOwnerHandle, _command: &Self::Command, _instance_id: u32) {}
+
+    /// 🙅️ The dispatch of an action ended in a failure.
+    fn mounted_action_refused(_owner: &ArtifactInstanceOperationOwnerHandle, _action: &str, _instance_id: u32) {}
+
     /// 📏️ Quotes a pending preparation retry; unconfigured editors have no retry demand.
     fn mounted_job_preparation_retry_demand(_operation: AppRenderOperationContext, _snapshot: &Self::Snapshot) -> Option<semio_framework_value::RetirementDemand> { None }
 
@@ -183,6 +189,11 @@
     /// `EditorApp<Self>`, where the contract lives (default: none, the first operation labels a transaction row).
     fn tool_intent_kinds(_tool: &str) -> &'static [&'static str] {
         &[]
+    }
+    /// 🪧️ This editor's name of one edit's history row — forwarded verbatim to `ArtifactApp::history_edit_label` by
+    /// `EditorApp<Self>`, where the contract lives (default: none, the framework names the row).
+    fn history_edit_label(_snapshot: &Self::Snapshot, _command: Option<&LocalizedLabel>, _forwards: &[&Self::Mutation], _inverse: &[&Self::Mutation]) -> Option<LocalizedLabel> {
+        None
     }
     /// 📣️ This editor's fault notices — forwarded verbatim to `ArtifactApp::fault_notices` by `EditorApp<Self>`, where the
     /// contract lives (default: none).
@@ -705,6 +716,14 @@
     /// 📎️ The import actions that read a picked file through the paged natural source instead of their arguments.
     const FILE_ACTIONS: &'static [semio_plugin_decl_app::FileActionSpec] = &[];
 
+    /// 🌧️ Admits a picked file and its action arguments to an editor-owned paged decoder.
+    fn admit_paged_file_action(
+        _action: &str, _args: &[u8], _snapshot: &Self::Snapshot,
+        _source: &mut Option<semio_plugin_decl_media::original_media::natural_source::NaturalFilePagedSource>,
+        _receiving: &mut Option<NaturalFileDecodeOwner<Vec<Self::Mutation>>>,
+        _cx: &mut semio_framework_job::StepContext<'_>,
+    ) -> Result<Option<bool>, semio_framework_job::OriginalTurnFailure> { Ok(None) }
+
     /// 🫴️ The reader of one picked file of a declared action: it takes the file in chunks and ends in the mutations the action makes of `snapshot`. The file itself reaches no event.
     fn file_action_stream(_action: &str, _args: Option<&semio_framework_value::DslValue>, _snapshot: &Self::Snapshot) -> Result<Box<dyn semio_plugin_decl_app::NaturalFileStream<Vec<Self::Mutation>>>, MediaError> {
         Err(MediaError::NotImplemented)
```

## `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs`

Plan ae prior live SHA-256 `4bf8ec23247903259d5e37e0c5192a77d9d4383ba20e564cae232a33b849f840`; current live SHA-256 `32b0cfed9d29c86ced0ebd042c48d1458ddd7f960e2088e6ecfd78fa52e99c81`; plan ae proposed SHA-256 `e71dc6b1de85c9a7251d9c187b0a69757be331b70f7de10fe698e8b19f76e60a`; current NEXT SHA-256 `f437fa8e08349b67e3a0a1dee2dbca72c6c25ec89eead65fea25535bb7e6a05a`; new proposed SHA-256 `d911bf64d0a75a93b301a79df0d5faa4f316bd36672ef719e4efed61739811b3`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs
@@ -71,6 +71,8 @@
     fn take_mounted_ui_refresh(instance_id: u32) -> bool { E::take_mounted_ui_refresh(instance_id) }
     fn mounted_ui_refresh_panel(owner: &ArtifactInstanceOperationOwnerHandle, instance_id: u32) -> Option<&'static str> { E::mounted_ui_refresh_panel(owner, instance_id) }
     fn take_mounted_ui_refresh_panel(owner: &ArtifactInstanceOperationOwnerHandle, instance_id: u32, panel_body: &'static str) -> bool { E::take_mounted_ui_refresh_panel(owner, instance_id, panel_body) }
+    fn tool_job_unbuilt(owner: &ArtifactInstanceOperationOwnerHandle, command: &Self::Command, instance_id: u32) { E::tool_job_unbuilt(owner, command, instance_id) }
+    fn mounted_action_refused(owner: &ArtifactInstanceOperationOwnerHandle, action: &str, instance_id: u32) { E::mounted_action_refused(owner, action, instance_id) }
     fn mounted_job_preparation_retry_demand(operation: AppRenderOperationContext, snapshot: &Self::Snapshot) -> Option<semio_framework_value::RetirementDemand> { E::mounted_job_preparation_retry_demand(operation, snapshot) }
     fn mounted_deferred_retirement_pending(instance_id: u32) -> bool { E::mounted_deferred_retirement_pending(instance_id) }
     fn mounted_job_maintenance_demands(instance_id: u32, body: usize) -> Result<RetirementDemand, ValueError> { E::mounted_job_maintenance_demands(instance_id, body) }
@@ -294,6 +296,9 @@
     fn tool_intent_kinds(tool: &str) -> &'static [&'static str] {
         E::tool_intent_kinds(tool)
     }
+    fn history_edit_label(snapshot: &Self::Snapshot, command: Option<&LocalizedLabel>, forwards: &[&Self::Mutation], inverse: &[&Self::Mutation]) -> Option<LocalizedLabel> {
+        E::history_edit_label(snapshot, command, forwards, inverse)
+    }
     fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
         E::fault_notices()
     }
```

The new panel arguments match the existing `🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs:274–275` caller, which passes `owner`, and the two trait definitions and `EditorApp` forwarding agree. The paged-file method remains required by `📜️declaration/📥️natural-file/🦀️.rs:596` and the energy editor override documented in [the previous review](rust-declaration-ad-drift-1941.md); neither dependency is staged in ae. The exact-base checks and candidate hashes were independently computed in `20261229T200009204Z-53916-r2dwym`; the scoped caller scan is `20261229T200022762Z-55589-e1z57f`. These are source-level checks, not a Rust typecheck or behavior test. Recheck all current source and dependency hashes and run affected Rust gates on the final closure. No shared source, stage or process was changed.
