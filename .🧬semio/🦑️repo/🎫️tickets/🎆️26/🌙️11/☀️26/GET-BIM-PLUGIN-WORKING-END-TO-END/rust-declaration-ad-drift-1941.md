# Rust declaration ad drift — 19:41 UTC

All three are in ad/06. Each full prior live base was reconstructed in memory and matched the pinned SHA. The two trait candidates retain live panel-refresh hooks together with ad refusal and history APIs. The editor trait also retains the pre-existing paged-file action method: current live removed it, but the live natural-file caller and energy editor still require its exact original signature. No replacement transition was evidenced. The forwarding app retains both pairs of hooks.

## `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`

Plan ad prior live SHA-256 `10da82e1cb0306df76441418b56e60e360230166bff56e6d8e27f0bd94f31526`; current live SHA-256 `cf2c044e8e3a7557e76d12ef6d52e78a8f1a952cff45803b4633bf8fc20e54dc`; plan ad proposed SHA-256 `a070f408adb0b16c3c512ca7a67e276610f0cbcdcfe765987fb23432f08f4925`; current NEXT SHA-256 `04936bcf181137a99b2376d8b0eeaa3b117475f94d0a00c56bce06833fe8be7b`; new proposed SHA-256 `c85e67fbe7b24c4a8c6d7f7602219e160989373f172da9ed2f49c2413470db4e`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs
@@ -124,6 +124,12 @@
 
     /// 📬️ Acknowledges the named panel debt after its scope enters the host outbox.
     fn take_mounted_ui_refresh_panel(_instance_id: u32, _panel_body: &'static str) -> bool { false }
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

Plan ad prior live SHA-256 `8705ccb7815e26a0eb7a1b4bb1433509bcf5e19a8f3839dc2899304cddb963f6`; current live SHA-256 `bb88f09ba7ad4c2f3621fa4450234a6a1d8c808ef201e471a85ee76061d2cd3a`; plan ad proposed SHA-256 `6a790403b0cc956cd8d096360f425719813852b05f7a6633b28836d903d5b09e`; current NEXT SHA-256 `2e99c62786ad943ffc9843bd33470fca224b6827fde95580512f7a63cfba73aa`; new proposed SHA-256 `a171bdc7b62338ede071ae45a393b4c3a3c8f1eda1c8feeb35864e623195a34b`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs
@@ -117,6 +117,12 @@
     /// 📬️ Acknowledges the named panel debt after its scope enters the host outbox.
     fn take_mounted_ui_refresh_panel(_instance_id: u32, _panel_body: &'static str) -> bool { false }
 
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

Plan ad prior live SHA-256 `ff40a9c73b6845311f895fec4caffda620e0b14610967c5160eabea01b52849a`; current live SHA-256 `4bf8ec23247903259d5e37e0c5192a77d9d4383ba20e564cae232a33b849f840`; plan ad proposed SHA-256 `3717fffde5b6757907787d93291b14fb8bb91cd456df7909fc37e1d613b74244`; current NEXT SHA-256 `f437fa8e08349b67e3a0a1dee2dbca72c6c25ec89eead65fea25535bb7e6a05a`; new proposed SHA-256 `e71dc6b1de85c9a7251d9c187b0a69757be331b70f7de10fe698e8b19f76e60a`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs
@@ -71,6 +71,8 @@
     fn take_mounted_ui_refresh(instance_id: u32) -> bool { E::take_mounted_ui_refresh(instance_id) }
     fn mounted_ui_refresh_panel(instance_id: u32) -> Option<&'static str> { E::mounted_ui_refresh_panel(instance_id) }
     fn take_mounted_ui_refresh_panel(instance_id: u32, panel_body: &'static str) -> bool { E::take_mounted_ui_refresh_panel(instance_id, panel_body) }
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

The prior base reconstruction removes the new panel hooks from live; for the editor trait it also restores the original paged-file method from the exact ad object, reproducing the entire pinned base. `📜️declaration/📥️natural-file/🦀️.rs:523,596` (SHA-256 `4c34f916124cf315d9e9075b5f66f0df01357c5c9aa77bcbc3738a7aa523df44`) has an `E: ArtifactEditor` caller; `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️editor-impl/🦀️.rs:72` (SHA-256 `f86aed5e18c3b8097154570842978239edea4e85173c1c425c8a56c150cfc966`) implements it. Neither path is in ad’s staged writes. Recheck these dependencies and all three source hashes before use.

Focused in-memory validation `20261229T194110353Z-95338-2qjjdr` verified all full base hashes, exactly one instance of each panel, refusal and history hook, the retained paged method and all corresponding `EditorApp` forwards. This is structural evidence, not Rust parsing, compilation or behavior validation; run the normal affected Rust tests and type/build gates on the final closure. No shared source, stage or process was changed.
