# Restored paged-file caller and editor pair — 00:23

## `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs`

Plan ah prior live SHA-256 `01c6fc6242c02c083ca2738fc8397e6f3b566b72cbb045b9f72f407a6d9970f7`; current live SHA-256 `192f96a564ad707064c8cfa37003c0a9c23573ce7e5b2c18d6e6fc7fd3702fba`; plan ah proposed SHA-256 `6a3dbf6a580db8ba9779c6cebad64b883fb5fca2f32bee69d911764225f8b212`; current NEXT SHA-256 `2e99c62786ad943ffc9843bd33470fca224b6827fde95580512f7a63cfba73aa`; new proposed SHA-256 `6a3dbf6a580db8ba9779c6cebad64b883fb5fca2f32bee69d911764225f8b212`.

The observed 00:20 withdrawal reversed: current live editor again contains the exact ah paged method, and current natural-file calls it. The complete result is exactly the ah object and the same as the reviewed 20:55 result. Preserve the restored method along with the panel and BIM hooks. This supersedes [the 00:20 review](rust-declaration-ah-drift-0020.md).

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

## `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs`

Current live SHA-256 `e67ebdc8f4a19ade85011e0c5c440b75916417332765ad2b165ae86c50ac5c5d`; proposed SHA-256 `e67ebdc8f4a19ade85011e0c5c440b75916417332765ad2b165ae86c50ac5c5d` (unchanged live). At line 591 the caller invokes the restored editor trait method, then enforces ownership invariants; the original fallback remains. This unstaged dependency requires a fresh exact pin.

## `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️editor-impl/🦀️.rs`

Current live SHA-256 `adbfe5b0da69818463468864f5ae5d5a78e48afb721452cc98496621cc1604ef`; proposed SHA-256 `adbfe5b0da69818463468864f5ae5d5a78e48afb721452cc98496621cc1604ef` (unchanged live). Its editor implementation overrides the same method at line 73. A focused scan of live framework plugin and energy Rust sources found these three references. Hashes and signature/call sites were inspected, not typechecked or executed; recheck all three inputs and other prerequisites before use. No source, stage, plan or process was changed.
