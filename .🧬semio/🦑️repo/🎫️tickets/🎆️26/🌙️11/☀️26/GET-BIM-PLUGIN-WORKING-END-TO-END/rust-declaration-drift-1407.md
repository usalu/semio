# Rust declaration concurrent drift — 14:07 UTC

Exact old live is reconstructed by removing only the newly added parent replay hook and its leading blank line; exact stage u object is the previously proposed result. Each proposed result keeps the live hook and all prior overlay changes. The diff applies to the full pinned current-live bytes. No source was changed.

## `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`

Prior live SHA-256 `873ea85225d331315f4b6b82a9c3516caa622931bb1bdadf38043704c8827bed`; current live SHA-256 `10da82e1cb0306df76441418b56e60e360230166bff56e6d8e27f0bd94f31526`; reviewed overlay SHA-256 `b6ee633175d79143554be9b84d6ceef54d95d69ddb32ad38250f8e5774cb4deb`; current NEXT SHA-256 `04936bcf181137a99b2376d8b0eeaa3b117475f94d0a00c56bce06833fe8be7b`; proposed SHA-256 `a070f408adb0b16c3c512ca7a67e276610f0cbcdcfe765987fb23432f08f4925`.

Prior proposed stage object SHA-256 `b6ee633175d79143554be9b84d6ceef54d95d69ddb32ad38250f8e5774cb4deb`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs
@@ -118,6 +118,12 @@
 
     /// 📬️ Acknowledges the refresh after the host has admitted its UI scope.
     fn take_mounted_ui_refresh(_instance_id: u32) -> bool { false }
+
+    /// 🫥️ A mounted tool request is retired before a job was built from it, cancelled or refused: no work object will report it.
+    fn tool_job_unbuilt(_owner: &ArtifactInstanceOperationOwnerHandle, _command: &Self::Command, _instance_id: u32) {}
+
+    /// 🙅️ The dispatch of an action ended in a failure.
+    fn mounted_action_refused(_owner: &ArtifactInstanceOperationOwnerHandle, _action: &str, _instance_id: u32) {}
 
     /// 📏️ Quotes a pending preparation step that needs a later original grant.
     fn mounted_job_preparation_retry_demand(_operation: AppRenderOperationContext, _snapshot: &Self::Snapshot) -> Option<semio_framework_value::RetirementDemand> { None }
@@ -536,6 +542,12 @@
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

Prior live SHA-256 `d0283eca7b14e6b23593af88285bc7803c58caa820ffa541afab02f0c4e047d8`; current live SHA-256 `8705ccb7815e26a0eb7a1b4bb1433509bcf5e19a8f3839dc2899304cddb963f6`; reviewed overlay SHA-256 `3326356f2038b51633958771333e7c30c3c7e51152a1fab3323f3cfc79fa895c`; current NEXT SHA-256 `2e99c62786ad943ffc9843bd33470fca224b6827fde95580512f7a63cfba73aa`; proposed SHA-256 `6a790403b0cc956cd8d096360f425719813852b05f7a6633b28836d903d5b09e`.

Prior proposed stage object SHA-256 `c6e8ff38714901640d4ffe9e2a76b9c56c943753d125ca3cc0dadbdc70cdc51c`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs
@@ -111,6 +111,12 @@
     /// 📬️ Acknowledges an admitted mounted UI refresh, if this editor owns one.
     fn take_mounted_ui_refresh(_instance_id: u32) -> bool { false }
 
+    /// 🫥️ A mounted tool request is retired before a job was built from it, cancelled or refused: no work object will report it.
+    fn tool_job_unbuilt(_owner: &ArtifactInstanceOperationOwnerHandle, _command: &Self::Command, _instance_id: u32) {}
+
+    /// 🙅️ The dispatch of an action ended in a failure.
+    fn mounted_action_refused(_owner: &ArtifactInstanceOperationOwnerHandle, _action: &str, _instance_id: u32) {}
+
     /// 📏️ Quotes a pending preparation retry; unconfigured editors have no retry demand.
     fn mounted_job_preparation_retry_demand(_operation: AppRenderOperationContext, _snapshot: &Self::Snapshot) -> Option<semio_framework_value::RetirementDemand> { None }
 
@@ -177,6 +183,11 @@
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

## `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs`

Prior live SHA-256 `4b5a22b25cbd6dfcfda59564cadadc2b5adf4b7f8fec4554d5e05eeba21bdb06`; current live SHA-256 `ff40a9c73b6845311f895fec4caffda620e0b14610967c5160eabea01b52849a`; reviewed overlay SHA-256 `ee8a300935bda26871f85665d7c1951a8b011ea85da9ff8455527df0dfaf79b8`; current NEXT SHA-256 `f437fa8e08349b67e3a0a1dee2dbca72c6c25ec89eead65fea25535bb7e6a05a`; proposed SHA-256 `3717fffde5b6757907787d93291b14fb8bb91cd456df7909fc37e1d613b74244`.

Prior proposed stage object SHA-256 `ee8a300935bda26871f85665d7c1951a8b011ea85da9ff8455527df0dfaf79b8`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs
@@ -69,6 +69,8 @@
     fn take_mounted_pending_effects_retry(instance_id: u32) -> bool { E::take_mounted_pending_effects_retry(instance_id) }
     fn mounted_ui_refresh_pending(instance_id: u32) -> bool { E::mounted_ui_refresh_pending(instance_id) }
     fn take_mounted_ui_refresh(instance_id: u32) -> bool { E::take_mounted_ui_refresh(instance_id) }
+    fn tool_job_unbuilt(owner: &ArtifactInstanceOperationOwnerHandle, command: &Self::Command, instance_id: u32) { E::tool_job_unbuilt(owner, command, instance_id) }
+    fn mounted_action_refused(owner: &ArtifactInstanceOperationOwnerHandle, action: &str, instance_id: u32) { E::mounted_action_refused(owner, action, instance_id) }
     fn mounted_job_preparation_retry_demand(operation: AppRenderOperationContext, snapshot: &Self::Snapshot) -> Option<semio_framework_value::RetirementDemand> { E::mounted_job_preparation_retry_demand(operation, snapshot) }
     fn mounted_deferred_retirement_pending(instance_id: u32) -> bool { E::mounted_deferred_retirement_pending(instance_id) }
     fn mounted_job_maintenance_demands(instance_id: u32, body: usize) -> Result<RetirementDemand, ValueError> { E::mounted_job_maintenance_demands(instance_id, body) }
@@ -292,6 +294,9 @@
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

## Dependency review and remaining proof

The three live hooks share the same return type Option<store::ParentReplayProbeFactory<Self::Snapshot, Self::Mutation>>; the wrapper delegates to E::parent_replay_probe_factory(), with type Snapshot = E::Snapshot and type Mutation = E::Mutation. Both traits declare StoreState and StoreMutationFor<Self::Snapshot> bounds. The factory declaration uses the same bounds, and the live store facade reexports it through the derived replay and lifted-store modules. Stage u does not replace those factory/reexport files. Overlay hook declarations and wrapper delegates for tool_job_unbuilt, mounted_action_refused and history_edit_label remain present and match across the two traits and wrapper. The prior editor-specific paged-file admission remains in its stage object and proposed result.

This is static type and dependency evidence, not a Rust typecheck: other unlisted dependencies may change concurrently and Rust compilation was not authorized here. Require current full-hash recheck, managed scoped Rust typecheck/tests on the combined source, and current owner review before landing.
