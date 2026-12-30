# Rust declaration af caller-preserving review — 20:13 UTC

The observed declarations no longer provide the panel hooks, but current live `projections/🦀️.rs:274–275` still calls both owner-bearing methods and its associated helper/tests remain. No completed withdrawal or replacement is evidenced in this source cut. Under the coordinator’s explicit instruction to preserve the currently required caller behavior, these candidates retain both af’s panel API and BIM’s staged refusal/history/paged APIs. Each af base is reconstructed exactly by adding only the panel declarations or forwards from the af object to current live. This is a source-level reconciliation, not proof of owner intent or a completed build.

## `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`

Plan af prior live SHA-256 `3fe19831aa1e2b75907f54c8687b83509315d1eb1e81e5764da4a037db14f373`; current live SHA-256 `10da82e1cb0306df76441418b56e60e360230166bff56e6d8e27f0bd94f31526`; plan af proposed SHA-256 `0bf3d57bb36ee733e6c75b807a921a9ca3e90df3ad80060a5249efafbe839a70`; current NEXT SHA-256 `04936bcf181137a99b2376d8b0eeaa3b117475f94d0a00c56bce06833fe8be7b`; new proposed SHA-256 `0bf3d57bb36ee733e6c75b807a921a9ca3e90df3ad80060a5249efafbe839a70`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs
@@ -118,6 +118,18 @@
 
     /// 📬️ Acknowledges the refresh after the host has admitted its UI scope.
     fn take_mounted_ui_refresh(_instance_id: u32) -> bool { false }
+
+    /// 📌️ The panel body whose completed mounted publication still owes a refresh.
+    fn mounted_ui_refresh_panel(_owner: &ArtifactInstanceOperationOwnerHandle, _instance_id: u32) -> Option<&'static str> { None }
+
+    /// 📬️ Acknowledges the named panel debt after its scope enters the host outbox.
+    fn take_mounted_ui_refresh_panel(_owner: &ArtifactInstanceOperationOwnerHandle, _instance_id: u32, _panel_body: &'static str) -> bool { false }
+
+    /// 🫥️ A mounted tool request is retired before a job was built from it, cancelled or refused: no work object will report it.
+    fn tool_job_unbuilt(_owner: &ArtifactInstanceOperationOwnerHandle, _command: &Self::Command, _instance_id: u32) {}
+
+    /// 🙅️ The dispatch of an action ended in a failure.
+    fn mounted_action_refused(_owner: &ArtifactInstanceOperationOwnerHandle, _action: &str, _instance_id: u32) {}
 
     /// 📏️ Quotes a pending preparation step that needs a later original grant.
     fn mounted_job_preparation_retry_demand(_operation: AppRenderOperationContext, _snapshot: &Self::Snapshot) -> Option<semio_framework_value::RetirementDemand> { None }
@@ -536,6 +548,12 @@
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

Plan af prior live SHA-256 `1c59157564d9ca6ed3dcdfc6b8201ae00404120693e301a6459b7241af90a8b0`; current live SHA-256 `2eb3c63cf64b9360b0c176249dc8fc43d0eea62f5edf7fac423fff94d47b8923`; plan af proposed SHA-256 `ac76b4cc059858ea9c1f3fdfb4a9b8bcf5528d77a205ff13ea2f4337e505338a`; current NEXT SHA-256 `2e99c62786ad943ffc9843bd33470fca224b6827fde95580512f7a63cfba73aa`; new proposed SHA-256 `ac76b4cc059858ea9c1f3fdfb4a9b8bcf5528d77a205ff13ea2f4337e505338a`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs
@@ -111,6 +111,18 @@
     /// 📬️ Acknowledges an admitted mounted UI refresh, if this editor owns one.
     fn take_mounted_ui_refresh(_instance_id: u32) -> bool { false }
 
+    /// 📌️ The panel body whose completed mounted publication still owes a refresh.
+    fn mounted_ui_refresh_panel(_owner: &ArtifactInstanceOperationOwnerHandle, _instance_id: u32) -> Option<&'static str> { None }
+
+    /// 📬️ Acknowledges the named panel debt after its scope enters the host outbox.
+    fn take_mounted_ui_refresh_panel(_owner: &ArtifactInstanceOperationOwnerHandle, _instance_id: u32, _panel_body: &'static str) -> bool { false }
+
+    /// 🫥️ A mounted tool request is retired before a job was built from it, cancelled or refused: no work object will report it.
+    fn tool_job_unbuilt(_owner: &ArtifactInstanceOperationOwnerHandle, _command: &Self::Command, _instance_id: u32) {}
+
+    /// 🙅️ The dispatch of an action ended in a failure.
+    fn mounted_action_refused(_owner: &ArtifactInstanceOperationOwnerHandle, _action: &str, _instance_id: u32) {}
+
     /// 📏️ Quotes a pending preparation retry; unconfigured editors have no retry demand.
     fn mounted_job_preparation_retry_demand(_operation: AppRenderOperationContext, _snapshot: &Self::Snapshot) -> Option<semio_framework_value::RetirementDemand> { None }
 
@@ -177,6 +189,11 @@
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
@@ -699,6 +716,14 @@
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

Plan af prior live SHA-256 `32b0cfed9d29c86ced0ebd042c48d1458ddd7f960e2088e6ecfd78fa52e99c81`; current live SHA-256 `ff40a9c73b6845311f895fec4caffda620e0b14610967c5160eabea01b52849a`; plan af proposed SHA-256 `d911bf64d0a75a93b301a79df0d5faa4f316bd36672ef719e4efed61739811b3`; current NEXT SHA-256 `f437fa8e08349b67e3a0a1dee2dbca72c6c25ec89eead65fea25535bb7e6a05a`; new proposed SHA-256 `d911bf64d0a75a93b301a79df0d5faa4f316bd36672ef719e4efed61739811b3`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs
@@ -69,6 +69,10 @@
     fn take_mounted_pending_effects_retry(instance_id: u32) -> bool { E::take_mounted_pending_effects_retry(instance_id) }
     fn mounted_ui_refresh_pending(instance_id: u32) -> bool { E::mounted_ui_refresh_pending(instance_id) }
     fn take_mounted_ui_refresh(instance_id: u32) -> bool { E::take_mounted_ui_refresh(instance_id) }
+    fn mounted_ui_refresh_panel(owner: &ArtifactInstanceOperationOwnerHandle, instance_id: u32) -> Option<&'static str> { E::mounted_ui_refresh_panel(owner, instance_id) }
+    fn take_mounted_ui_refresh_panel(owner: &ArtifactInstanceOperationOwnerHandle, instance_id: u32, panel_body: &'static str) -> bool { E::take_mounted_ui_refresh_panel(owner, instance_id, panel_body) }
+    fn tool_job_unbuilt(owner: &ArtifactInstanceOperationOwnerHandle, command: &Self::Command, instance_id: u32) { E::tool_job_unbuilt(owner, command, instance_id) }
+    fn mounted_action_refused(owner: &ArtifactInstanceOperationOwnerHandle, action: &str, instance_id: u32) { E::mounted_action_refused(owner, action, instance_id) }
     fn mounted_job_preparation_retry_demand(operation: AppRenderOperationContext, snapshot: &Self::Snapshot) -> Option<semio_framework_value::RetirementDemand> { E::mounted_job_preparation_retry_demand(operation, snapshot) }
     fn mounted_deferred_retirement_pending(instance_id: u32) -> bool { E::mounted_deferred_retirement_pending(instance_id) }
     fn mounted_job_maintenance_demands(instance_id: u32, body: usize) -> Result<RetirementDemand, ValueError> { E::mounted_job_maintenance_demands(instance_id, body) }
@@ -292,6 +296,9 @@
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

The exact unstaged live projection witness `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs` SHA-256 `ff2d41712100cede4c840a6e2890bc93edcf3055749cdc3689b088aee23f07d9` invokes `A::mounted_ui_refresh_panel(owner, render_operation.app_instance_id)` and `A::take_mounted_ui_refresh_panel(owner, render_operation.app_instance_id, panel)` at lines 274–275. `📥️staging/🪟️projections/📌️scoped/🦀️.rs` remains its helper; the witness contains focused helper tests at lines 50–74. No af write updates the projection caller. Pin and recheck this witness, the three live files and full proposal hashes before using this review. If the owner’s companion withdrawal lands, reassess instead of restoring the feature against it.

The retained paged-file editor method is required by the unstaged natural-file caller and energy override documented in [the ad review](rust-declaration-ad-drift-1941.md). Exact base/candidate checks `20261229T201149194Z-85588-pqtndk`; caller scan `20261229T201202454Z-86189-xu8haq`. The same full af proposal buffers previously received the differential parser check in [ae parser evidence](rust-declaration-ae-parser-2001.md), but no new compilation or behavior test was run here. Recheck dependencies and run the affected Rust gates. No shared source, stage or process was changed.
