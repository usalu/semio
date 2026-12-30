# ah declaration drift at 00:20

## `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs`

Plan ah prior live SHA-256 `01c6fc6242c02c083ca2738fc8397e6f3b566b72cbb045b9f72f407a6d9970f7`; current live SHA-256 `01c6fc6242c02c083ca2738fc8397e6f3b566b72cbb045b9f72f407a6d9970f7`; plan ah proposed SHA-256 `6a3dbf6a580db8ba9779c6cebad64b883fb5fca2f32bee69d911764225f8b212`; current NEXT SHA-256 `2e99c62786ad943ffc9843bd33470fca224b6827fde95580512f7a63cfba73aa`; new proposed SHA-256 `49bc7354d35243a5f15c87aec62cc85424c321efad28a576cf4865f8e73a43ac`.

The current editor equals the ah prior base; the independently introduced paged-file hook observed at 20:55 has since been withdrawn. Preserve the owner panel hooks and add the three ah BIM hooks while omitting that now-unreferenced staged method.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs
@@ -117,6 +117,12 @@
     /// 📬️ Consumes the matching panel request after the host admits its scope.
     fn take_mounted_ui_refresh_panel(_owner: &ArtifactInstanceOperationOwnerHandle, _instance_id: u32, _panel: &'static str) -> bool { false }
 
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
```
