# 🧵️ Plan: running jobs show progress on the canvas

Status: planned from reading; nothing compiled; no existing file changed. **Part 1** (shared framework batch: repaint limit, progress scope, stage and total, previews, Escape order, announcements on the web) is written as anchored edits and stands alone. **Part 2** (native app, pause and continue) comes after it. Paths: `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`, `UI` = `🧰️framework/🔨️modules/🖱️ui/🧬️contract`, `E` = draw `✏️editor`, `X` = `✏️s/🔌️plugins`. The framework files of part 1 are the headings under "Part 1"; no overlap with the file lists of `📢️plan-export-notices.md`, and `📚️plan-batch-files.md` lists no framework files.

A draw-only step is not done: draw has no body that shows only progress, and repainting its document panels per checkpoint has no time floor.

## Cause
A draw job reports `Progress`; the typed operation keeps the count and asks `take_operation_progress_scope` for the app's `operation_progress_scope`, default `UiDirtyScope::None` (`P/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs:201`). Draw does not override it and renders no `doc.operations()`. The stage text is published as `PreviewReady`, which the operation ignores (`P/🧵️retained-command/🔄️full-operation/🦀️.rs:645`). The channel itself (rows, controls, Cancel, reveal delay, web ui-refresh lane) exists and is used by raster, process3d and others.

## Design
- Gate (`P/⏳️operation-progress/🚦️gate`, Rust, TS, fixture; written, unmounted): no progress paint before 150 ms, then at most one per 100 ms and only on a change; previews do not wait (first at once, later at most one per 100 ms); one closing paint only if something was painted; no allocation in the Rust gate.
- An operation never shown is not a row, so no app shows it.
- The overlay above the canvas holds the rows and the Escape marker; the body tree always has the same shape.
- The web client announces: it sees rows appear and go and gets every completion with its fault. No guest state is added.
- Escape: focused control → job or preview → tool (`escape_step`, fixture `order`). One press, one taker.

| Announcement | EN | DE |
|---|---|---|
| start | {label}: started | {label}: gestartet |
| again, 10 s after the last one | {label}: still running | {label}: läuft noch |
| end | {label}: finished / cancelled / failed | {label}: fertig / abgebrochen / fehlgeschlagen |

| Escape handler today | Where | In the order |
|---|---|---|
| text overlay commits; panel fields, completion list, tree row, dialogs, outline | `R/🧱️elements/📐️Canvas2dHost/🔤️text-overlay/🟦️.tsx:264`, `🗣️Interpreter/✍️input-views/🟦️.tsx:364,387`, `🚪️close-guard/🟦️.tsx:41`, `📐️Canvas2dHost/🌳️outline/🟦️.tsx:60` | control |
| canvas text field sends `canvasEscape` | `📐️Canvas2dHost/🔤️text-edit/🟦️.tsx:110` | goes through the action: job first |
| gumball drag (capture listener), keyboard cursor | `📐️Canvas2dHost/🧭️gumball/🟦️.tsx:326`, `🎯️keyboard-cursor/🟦️.tsx` | tool; they stand back while a job is held |
| shell gesture keys, utility/tool disarm | `🏛️ShellHost/⌨️gesture-keys/🟦️.ts:73`, `🔸️document-transfer-ref/🟦️.tsx:170` | job first, no disarm |
| guest `canvasEscape`: preview drop, trace cancel; canvas tool; group/selection at rest | `E/🎮️commands/🚪️canvas-escape/🦀️.rs:18-27` | job, then tool |

## Jobs in draw
Joining once covers every typed operation: Boolean and offset preview, outline stroke, flatten, offset path, eraser, simplify, SVG/PDF/image import, PNG/PDF/SVG export, shape builder faces. Trace and scene preparation: after part 2.

## Part 1: edits, in order

### 1. Mount the gate

**`P/♻️cancellation/🦀️.rs`** — crate `semio-plugin-operation`, which both users depend on; `serde_json` is already a dev-dependency

Find:
````
mod lifted_view;
````
Replace:
````
mod lifted_view;
#[path = "../⏳️operation-progress/🚦️gate/🦀️.rs"]
pub mod progress_gate;
````

### 2. Builders for an overlay
**`UI/🏗️builder/📚️stack-container-text-and-button-builders/🦀️.rs`**

Find:
````
/// ↔️ A horizontal [`stack`].

````
Replace:
````
/// 🥞️ A container whose floating children are drawn above the others.
pub fn overlay() -> StackBuilder {
    StackBuilder { base: NodeBase::with_layout(crate::LayoutSpec::Overlay(Default::default())) }
}

/// 🎈️ A box that takes no room in its parent and hugs its children.
pub fn floating() -> StackBuilder {
    StackBuilder { base: NodeBase::with_layout(crate::LayoutSpec::Absolute(Default::default())) }
}

/// ↔️ A horizontal [`stack`].

````

**`UI/🏗️builder/🧱️built-node-and-base/🦀️.rs`**

Find:
````
    fn with_layout(layout: crate::LayoutSpec) -> Self {
````
Replace:
````
    pub(super) fn with_layout(layout: crate::LayoutSpec) -> Self {
````

### 3. The operation
**`P/🧵️retained-command/🔄️full-operation/🦀️.rs`**

Find:
````
use semio_plugin_operation::ToolCancellationLease;

````
Replace:
````
use semio_plugin_operation::ToolCancellationLease;
use semio_plugin_operation::progress_gate::{ProgressGate, Shown};

````

**`P/🧵️retained-command/🔄️full-operation/🦀️.rs`**

Find:
````
    pub progress_pending: bool,

````
Replace:
````
    pub progress_pending: bool,
    pub progress_gate: ProgressGate,
    pub stage_bytes: [u8; 192],
    pub stage_length: u8,

````

**`P/🧵️retained-command/🔄️full-operation/🦀️.rs`**

Find:
````
semio_framework_job::JobOutcomeView::CheckpointReady{applied_progress,..}=>{let next=self.progress.unwrap_or(0).max(applied_progress);self.progress_pending|=self.progress!=Some(next);self.progress=Some(next);},
````
Replace:
````
semio_framework_job::JobOutcomeView::CheckpointReady{applied_progress,..}=>{let next=self.progress.unwrap_or(0).max(applied_progress);self.progress=Some(next);let now=cx.now_us().unwrap_or(0);let(done,total,stage)=self.stage_view();self.progress_pending|=self.progress_gate.offer(now,Shown{done:done.unwrap_or(next),total,stage:&stage.0,cancelling:self.user_cancel_requested});},
````

**`P/🧵️retained-command/🔄️full-operation/🦀️.rs`**

Find:
````
            if self.terminal_seen&&(self.progress.is_some()||self.contract.is_some_and(|contract|matches!(contract.shape,semio_framework::ToolExecutionShape::Resumable))){self.progress_pending=true;}

````
Replace:
````
            if self.terminal_seen&&self.progress_gate.painted(){self.progress_pending=true;}

````

**`P/🧵️retained-command/🔄️full-operation/🦀️.rs`**

Find:
````
        if (self.progress.is_some()||self.contract.is_some_and(|contract|matches!(contract.shape,semio_framework::ToolExecutionShape::Resumable))){self.progress_pending=true;}
        if let Some(lease)=self.cancellation_lease.as_ref(){lease.cancel();}
````
Replace:
````
        if self.progress_gate.painted(){self.progress_pending=true;}
        if let Some(lease)=self.cancellation_lease.as_ref(){lease.cancel();}
````

**`P/🧵️retained-command/🔄️full-operation/🦀️.rs`**

Find:
````
                semio_framework_job::JobOutcomeView::Cancelled{..}=>if let Some(lease)=self.cancellation_lease.as_ref(){lease.cancel();},

````
Replace:
````
                semio_framework_job::JobOutcomeView::PreviewReady{payload,..}=>if let Some(page)=payload.page(0).filter(|page|page.len()<=self.stage_bytes.len()){
                    self.stage_bytes[..page.len()].copy_from_slice(page);
                    self.stage_length=page.len() as u8;
                    let now=cx.now_us().unwrap_or(0);
                    let preview=self.stage_field("preview").and_then(|value|value.as_u64()).unwrap_or(0);
                    if preview>0{self.progress_pending|=self.progress_gate.offer_preview(now,preview);}
                },
                semio_framework_job::JobOutcomeView::Cancelled{..}=>if let Some(lease)=self.cancellation_lease.as_ref(){lease.cancel();},

````

Add to the `impl` of `MountedTypedCommandFullOperation` in the same file:
````rust
    /// 🔎️ One field of the last published stage.
    pub fn stage_field(&self, name: &str) -> Option<serde_json::Value> {
        serde_json::from_slice::<serde_json::Value>(&self.stage_bytes[..usize::from(self.stage_length)]).ok()?.get(name).cloned()
    }
    /// 📏️ Finished units, total units and the `(en, de)` stage sentence, as last published.
    pub fn stage_view(&self) -> (Option<u64>, Option<u64>, (String, String)) {
        let text = |name: &str| self.stage_field(name).and_then(|value| value.as_str().map(str::to_string)).unwrap_or_default();
        (self.stage_field("done").and_then(|value| value.as_u64()), self.stage_field("total").and_then(|value| value.as_u64()), (text("en"), text("de")))
    }
````

**`P/🧵️retained-command/🔄️full-operation/📥️emission/🦀️.rs`**

Find:
````
progress:None,progress_pending:false,
````
Replace:
````
progress:None,progress_pending:false,progress_gate:Default::default(),stage_bytes:[0;192],stage_length:0,
````

**`P/🧵️retained-command/🪟️mounted/♻️frontier/🦀️.rs`**

Find:
````
progress:None,progress_pending:false,
````
Replace:
````
progress:None,progress_pending:false,progress_gate:Default::default(),stage_bytes:[0;192],stage_length:0,
````

**`P/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs`** — the third constructor

Find:
````
                progress_pending: false,

````
Replace:
````
                progress_pending: false,
                progress_gate: Default::default(),
                stage_bytes: [0; 192],
                stage_length: 0,

````

**`P/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/📦️driver/🦀️.rs`** — every occurrence (1)

Find:
````
progress_pending: false,
````
Replace:
````
progress_pending: false, progress_gate: Default::default(), stage_bytes: [0; 192], stage_length: 0,
````

**`P/🧪️tests/🔬️app-typed-command-full-operation/📌️document-cancellation-and-latest-wins-keys/🦀️.rs`** — every occurrence (1)

Find:
````
progress_pending: false,
````
Replace:
````
progress_pending: false, progress_gate: Default::default(), stage_bytes: [0; 192], stage_length: 0,
````

**`P/🧪️tests/🔬️app-typed-command-full-operation/🚫️cancellation-publication-boundaries/🦀️.rs`** — every occurrence (1)

Find:
````
progress_pending: false,
````
Replace:
````
progress_pending: false, progress_gate: Default::default(), stage_bytes: [0; 192], stage_length: 0,
````

**`P/🧪️tests/🔬️app-typed-command-full-operation/⚖️slot-and-publication-fairness/🦀️.rs`** — every occurrence (3)

Find:
````
progress_pending: false,
````
Replace:
````
progress_pending: false, progress_gate: Default::default(), stage_bytes: [0; 192], stage_length: 0,
````

**`P/🧪️tests/♻️publication-retirement-authority/🦀️.rs`** — every occurrence (2)

Find:
````
progress_pending:false,
````
Replace:
````
progress_pending:false, progress_gate: Default::default(), stage_bytes: [0; 192], stage_length: 0,
````

**`P/🧪️tests/♻️publication-retirement-authority/🦀️.rs`** — every occurrence (1)

Find:
````
progress_pending: false,
````
Replace:
````
progress_pending: false, progress_gate: Default::default(), stage_bytes: [0; 192], stage_length: 0,
````

### 4. Rows, controls, overlay
**`P/♻️cancellation/🛬️lifted/👁️view/🦀️.rs`**

Find:
````
    pub cancelling: bool,

````
Replace:
````
    pub cancelling: bool,
    /// 📏️ Total units, when the work knows them.
    pub total: Option<u64>,
    /// 🪧️ The `(en, de)` sentence of the running stage.
    pub stage: (String, String),

````

**`P/🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs`** — a queued operation was never painted, so it is no row

Find:
````
        self.latest_wins_commands.each_id(|id| {
            if self.tool_operations.get(id).is_some() { return }
            let Some(pending) = self.latest_wins_commands.get(id) else { return };
            let (Some(admission), Some(meta)) = (pending.admission.as_ref(), pending.meta.as_ref()) else { return };
            if pending.closing || !matches!(admission.proof.contract().shape, semio_framework::ToolExecutionShape::Resumable) { return }
            let Some(label) = self.registry.get(&admission.verb).map(|definition| definition.label.clone()).or_else(|| self.registry.get_command(&admission.verb).map(|definition| definition.label.clone())) else { return };
            result.push(ArtifactOperationProgress {
                tool_id: admission.verb.clone(),
                actor: meta.actor.as_str().to_owned(),
                app_instance_id: meta.instance_id,
                window_id: meta.view_state.as_deref().and_then(|view| view.window_id.clone()),
                operation_id: pending.operation.operation.0,
                generation: pending.operation.generation.0,
                label,
                completed_units: 0,
                cancelling: pending.cancel_requested || pending.lease.as_ref().is_some_and(|lease| lease.cancel_token().is_cancelled_now()),
            });
        });

````
Replace:
````

````

**`P/🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs`** — unseen operations are no rows, and neither is a released gesture or typed value waiting to be published: no row means no Cancel button and no Escape target, both from one place (`cancellable`); existing snapshot tests must paint first

Find:
````
            let Some(completed_units) = operation.progress.or(resumable.then_some(0)) else { return };

````
Replace:
````
            if !operation.progress_gate.visible() || A::input_only(&operation.verb) { return }
            let Some(completed_units) = operation.progress.or(resumable.then_some(0)) else { return };

````

**`P/🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs`**

Find:
````
                completed_units,
                cancelling: operation.cancellation_lease.as_ref().is_some_and(|lease| lease.cancel_token().is_cancelled_now()),

````
Replace:
````
                completed_units: operation.stage_view().0.unwrap_or(completed_units),
                total: operation.stage_view().1,
                stage: operation.stage_view().2,
                cancelling: operation.cancellation_lease.as_ref().is_some_and(|lease| lease.cancel_token().is_cancelled_now()),

````

**`P/⏳️operation-progress/🦀️.rs`** — the count is no longer live; the client announces

Find:
````
            .live(Liveness::Polite)

````
Replace:
````

````

**`P/⏳️operation-progress/🦀️.rs`**

Find:
````
        let progress = progress(operation.completed_units as f64, UiLabel::try_from(caption.as_str()).map_err(|_| ui_assembly_error("operation-progress.value"))?)

````
Replace:
````
        let stage = match locale { Locale::En => &operation.stage.0, Locale::De => &operation.stage.1 };
        let value = if stage.is_empty() { caption.as_str() } else { stage.as_str() };
        let progress = progress(operation.completed_units as f64, UiLabel::try_from(value).map_err(|_| ui_assembly_error("operation-progress.value"))?);
        let progress = match operation.total { Some(total) => progress.total(total as f64), None => progress };
        let progress = progress

````

**`P/⏳️operation-progress/🦀️.rs`**

Find:
````
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
````
Replace:
````
/// 🪟️ Puts the running operations above `node` without moving it; the body always has this shape, so the surface is never remounted. `escape_held` says that Escape ends a job or a preview, not the tool.
pub fn with_operation_overlay(node: BuiltNode, status: &[ArtifactOperationProgress], escape_held: bool, controller: &str, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let marker = column()
        .try_id(if escape_held || !status.is_empty() { "framework.operations.held" } else { "framework.operations.free" })
        .map_err(|_| ui_assembly_error("operation-progress.marker-id"))?
        .try_build()
        .map_err(|_| ui_assembly_error("operation-progress.marker"))?;
    let controls = floating()
        .try_id("framework.operations.overlay")
        .map_err(|_| ui_assembly_error("operation-progress.overlay-id"))?
        .try_children([operation_progress_controls(status, controller, locale)?, marker])
        .map_err(|_| ui_assembly_error("operation-progress.overlay-children"))?
        .try_build()
        .map_err(|_| ui_assembly_error("operation-progress.overlay"))?;
    overlay()
        .try_id("framework.operations.host")
        .map_err(|_| ui_assembly_error("operation-progress.host-id"))?
        .try_children([controls, node])
        .map_err(|_| ui_assembly_error("operation-progress.host-children"))?
        .try_build()
        .map_err(|_| ui_assembly_error("operation-progress.host"))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
````

Literals of `ArtifactOperationProgress` in app tests:
**`X/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/📶️progress/🦀️.rs`**

Find:
````
completed_units:7,
````
Replace:
````
completed_units:7,total:None,stage:Default::default(),
````

**`X/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/📥️import-and-progress/🦀️.rs`**

Find:
````
completed_units: 7,

````
Replace:
````
completed_units: 7,
        total: None,
        stage: Default::default(),

````

**`X/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🔬️unit/🦀️.rs`**

Find:
````
completed_units: 2, 
````
Replace:
````
completed_units: 2, total: None, stage: Default::default(), 
````

**`X/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🌉️actions/🦀️.rs`**

Find:
````
completed_units: 3, 
````
Replace:
````
completed_units: 3, total: None, stage: Default::default(), 
````

**`X/📖️playbook/🧩️extensions/🌀️procedural/🧪️tests/🔬️unit/🦀️.rs`**

Find:
````
completed_units: 9, 
````
Replace:
````
completed_units: 9, total: None, stage: Default::default(), 
````

**`X/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/📶️progress/🦀️.rs`**

Find:
````
completed_units: fixture["completed"].as_u64().unwrap(),
````
Replace:
````
completed_units: fixture["completed"].as_u64().unwrap(), total: None, stage: Default::default(),
````

### 5. Join, and Escape in the guest
**`P/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`**

Find:
````
    fn operation_progress_scope() -> UiDirtyScope {
        UiDirtyScope::None
    }

````
Replace:
````
    fn operation_progress_scope() -> UiDirtyScope {
        UiDirtyScope::None
    }
    /// ✍️ Whether this verb only publishes input the person has already finished; such an operation is never a row.
    fn input_only(_verb: &str) -> bool {
        false
    }
    /// ⎋️ Asked while the window has a running operation: `true` if `action` is this app's Escape, which then only cancels it; the app drops that job's previews here.
    fn escape_operations(_action: &str, _app_instance_id: u32) -> bool {
        false
    }

````

**`P/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs`**

Find:
````
    fn operation_progress_scope() -> UiDirtyScope {
        UiDirtyScope::None
    }

````
Replace:
````
    fn operation_progress_scope() -> UiDirtyScope {
        UiDirtyScope::None
    }
    /// ✍️ Whether this verb only publishes input the person has already finished; such an operation is never a row.
    fn input_only(_verb: &str) -> bool {
        false
    }
    /// ⎋️ Forwarded to `ArtifactApp::escape_operations`.
    fn escape_operations(_action: &str, _app_instance_id: u32) -> bool {
        false
    }

````

**`P/📜️declaration/🪟️surface/👁️artifact-viewer-trait/🦀️.rs`**

Find:
````
    fn operation_progress_scope() -> UiDirtyScope {
        UiDirtyScope::None
    }

````
Replace:
````
    fn operation_progress_scope() -> UiDirtyScope {
        UiDirtyScope::None
    }
    /// ✍️ Whether this verb only publishes input the person has already finished; such an operation is never a row.
    fn input_only(_verb: &str) -> bool {
        false
    }
    /// ⎋️ Forwarded to `ArtifactApp::escape_operations`.
    fn escape_operations(_action: &str, _app_instance_id: u32) -> bool {
        false
    }

````

**`P/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs`**

Find:
````
        E::operation_progress_scope()
    }

````
Replace:
````
        E::operation_progress_scope()
    }
    /// ✍️ Whether this verb only publishes input the person has already finished; such an operation is never a row.
    fn input_only(verb: &str) -> bool { E::input_only(verb) }
    fn escape_operations(action: &str, app_instance_id: u32) -> bool {
        E::escape_operations(action, app_instance_id)
    }

````

**`P/📜️declaration/🪟️surface/📖️viewer-app/🦀️.rs`**

Find:
````
        V::operation_progress_scope()
    }

````
Replace:
````
        V::operation_progress_scope()
    }
    /// ✍️ Whether this verb only publishes input the person has already finished; such an operation is never a row.
    fn input_only(verb: &str) -> bool { V::input_only(verb) }
    fn escape_operations(action: &str, app_instance_id: u32) -> bool {
        V::escape_operations(action, app_instance_id)
    }

````

**`P/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs`**

Find:
````
        if action == CANCEL_TYPED_OPERATION_ACTION_ID {
            return self.tools.dispatch_operation_cancellation(args, meta).await.map(Some).map_err(semio_framework_job::OriginalTurnFailure::from);
        }

````
Replace:
````
        if action == CANCEL_TYPED_OPERATION_ACTION_ID {
            return self.tools.dispatch_operation_cancellation(args, meta).await.map(Some).map_err(semio_framework_job::OriginalTurnFailure::from);
        }
        if let Some(cancel) = self.tools.escape_cancellation(meta) {
            if A::escape_operations(action, meta.instance_id) {
                return self.tools.dispatch_operation_cancellation(Some(&cancel), meta).await.map(Some).map_err(semio_framework_job::OriginalTurnFailure::from);
            }
        }

````

**`P/🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs`** — add `use semio_plugin_operation::progress_gate::{escape_target, Target};`

Find:
````
    /// ⏳️ The app's declared operation-progress scope
````
Replace:
````
    /// ⎋️ The cancellation arguments for the newest painted operation of the dispatching window.
    pub fn escape_cancellation(&self, meta: &ActionMeta) -> Option<DslValue> {
        let window = meta.view_state.as_deref().and_then(|view| view.window_id.as_deref());
        let rows = self.operation_progress_snapshot();
        let targets = rows.iter().map(|row| Target { operation_id: row.operation_id, window: row.window_id.clone(), visible: true, cancelling: row.cancelling }).collect::<Vec<_>>();
        let id = escape_target(&targets, window)?;
        let row = rows.iter().find(|row| row.operation_id == id)?;
        Some(DslValue::object([("operationId".to_string(), DslValue::String(format!("{:016x}", row.operation_id))), ("generation".to_string(), DslValue::String(format!("{:016x}", row.generation)))]))
    }

    /// ⏳️ The app's declared operation-progress scope
````

**`E/🖥️play-app/🦀️.rs`**

Find:
````
    /// 🎯️ What a selection or hover of the canvas domains repaints;
````
Replace:
````
    /// ⏳️ Only the canvas body shows running operations.
    fn operation_progress_scope() -> semio_framework::kernel::UiDirtyScope {
        semio_framework::kernel::UiDirtyScope::Partial { window_bodies: vec![DRAWING_PLAY_BODY_COMPOSITE.to_string()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false }
    }

    fn escape_operations(action: &str, app_instance_id: u32) -> bool {
        if action != "canvasEscape" { return false; }
        semio_s_artifact_draw_drawing_editor_tool::region_preview::cancel(app_instance_id);
        true
    }

    fn input_only(verb: &str) -> bool {
        crate::DRAWING_GESTURE_TOOL_IDS.contains(&verb) || verb == "patchLayers"
    }

    /// 🎯️ What a selection or hover of the canvas domains repaints;
````

**`E/🖥️play-app/🦀️.rs`** — import `DRAWING_PLAY_CONTROLLER_ID` from the interaction crate

Find:
````
    }?;
    Ok(semio_plugin::built_to_component_tree(root))
}

````
Replace:
````
    }?;
    let root = if body_key == DRAWING_PLAY_BODY_COMPOSITE { semio_plugin::app::operation_progress::with_operation_overlay(root, doc.operations(), doc.render_operation().is_some_and(|operation| semio_s_artifact_draw_drawing_editor_tool::region_preview::request(operation.app_instance_id, operation.canonical_base_revision).is_some()), DRAWING_PLAY_CONTROLLER_ID, view_state.locale)? } else { root };
    Ok(semio_plugin::built_to_component_tree(root))
}

````

**What the person may cancel.** Two questions are kept apart. *May the person cancel it*: every operation that is a row (`cancellable`, fixture `cancel`), so Escape and the Cancel button always have the same targets; `input_only` verbs are no rows. Divide, trim, merge, crop, knife, shape builder, blob brush, outline, offset, flatten, simplify, eraser, imports and exports are all rows. A cancelled job publishes nothing, so the drawing stays as it was. *May the switch end it unasked*: `abandonable`, part 3.

**`E/🖐️gesture-owners/🦀️.rs`** — applied after `🧩️prepared-copies/apply-multi-user.py`: Escape must not forget a released gesture that is still to be repeated

Find:
````
Some(DrawingCommand::CanvasPointerDown(_) | DrawingCommand::CanvasEscape(_))) { self.retained = None; }
````
Replace:
````
Some(DrawingCommand::CanvasPointerDown(_))) { self.retained = None; }
````

### 6. Stage, total and preview number from the job
`advance_from_source` (`🔨️modules/🧵️job/📬️outcome/📤️publication/🦀️.rs:43`) accepts a borrowed source but requires the same bytes at the same address until the publication closes (`:26,35-36`); hence a field of the job, like `checkpoint_target`.
**`P/🧵️retained-command/🧵️retained-command-job/🦀️.rs`**

Find:
````
    Static { kind: JobPublicationKind, bytes: &'static [u8] },

````
Replace:
````
    Static { kind: JobPublicationKind, bytes: &'static [u8] },
    Measured { length: usize },

````

**`P/🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs`**

Find:
````
    /// 📣️ Whether this work reports phase previews and resumable checkpoints;
````
Replace:
````
    /// 📏️ Finished and total units, when the work knows them.
    fn measure(&self) -> Option<(u64, u64)> {
        None
    }
    /// 🫧️ Counts the preview geometry this work has written; `0` without any.
    fn preview_sequence(&self) -> u64 {
        0
    }
    /// 📣️ Whether this work reports phase previews and resumable checkpoints;
````

**`P/🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs`**

Find:
````
    fn reports_progress(&self) -> bool { (**self).reports_progress() }

````
Replace:
````
    fn reports_progress(&self) -> bool { (**self).reports_progress() }
    fn measure(&self) -> Option<(u64, u64)> { (**self).measure() }
    fn preview_sequence(&self) -> u64 { (**self).preview_sequence() }

````

**`P/🧵️retained-command/🧵️retained-command-job/🦀️.rs`**

Find:
````
    pub(super) checkpoint_target: [MaybeUninit<u8>; ARTIFACT_COMMAND_CHECKPOINT_MAXIMUM_BYTES],

````
Replace:
````
    pub(super) checkpoint_target: [MaybeUninit<u8>; ARTIFACT_COMMAND_CHECKPOINT_MAXIMUM_BYTES],
    pub(super) measured: [u8; 192],

````

**`P/🧵️retained-command/🧵️retained-command-job/🦀️.rs`**

Find:
````
            checkpoint_target: [MaybeUninit::uninit(); ARTIFACT_COMMAND_CHECKPOINT_MAXIMUM_BYTES],

````
Replace:
````
            checkpoint_target: [MaybeUninit::uninit(); ARTIFACT_COMMAND_CHECKPOINT_MAXIMUM_BYTES],
            measured: [0; 192],

````

**`P/🧵️retained-command/🧵️retained-command-job/🦀️.rs`**

Find:
````
        if self.progress_steps >= self.progress_interval { self.progress_steps = 0; self.preview(bytes); }

````
Replace:
````
        if self.progress_steps < self.progress_interval { return; }
        self.progress_steps = 0;
        let work = self.work.as_deref();
        let measure = work.and_then(|work| work.measure());
        let preview = work.map_or(0, |work| work.preview_sequence());
        if (measure.is_none() && preview == 0) || !self.reports_progress() { return self.preview(bytes); }
        let done = measure.map_or(self.work_progress, |(done, _)| done);
        let total = measure.map_or_else(|| "null".to_string(), |(_, total)| total.to_string());
        let mut target = &mut self.measured[..];
        let written = std::io::Write::write_all(&mut target, &bytes[..bytes.len().saturating_sub(1)]).and_then(|()| std::io::Write::write_fmt(&mut target, format_args!(",\"done\":{done},\"total\":{total},\"preview\":{preview}}}")));
        let length = 192 - target.len();
        match written {
            Ok(()) => self.pending_publication = Some(ArtifactCommandPublication::Measured { length }),
            Err(_) => self.preview(bytes),
        }

````

**`P/🧵️retained-command/🧵️retained-command-job/🦀️.rs`**

Find:
````
            Some(ArtifactCommandPublication::Static { kind, bytes }) => {

````
Replace:
````
            Some(ArtifactCommandPublication::Measured { length }) => {
                let result = self.publication.advance_from_source(JobPublicationKind::Preview, &self.measured[..length], cx).map_err(|failure|failure.primary_value().cloned().unwrap_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original publication advance refused")))?;
                if result.is_some() { self.publication_delivered = true; }
                Ok(result)
            }
            Some(ArtifactCommandPublication::Static { kind, bytes }) => {

````

Draw's region job implements `measure` as `(workspace.at, workspace.jobs.len())`, or `Plan::progress()` for one pathfinder job.

**Shape builder.** `prepareFaces` is a typed operation, so it shows here; delete its own bar from `🧵️plan-regions.md` section D2 (`FaceView::progress`, `face_cache::progress`, both `overlay:face-progress` records).

### 7. Web client: Escape and announcements
**`R/🧱️elements/🏛️ShellHost/⌨️gesture-keys/🟦️.ts`** — the gesture state's new field, its fixture, oracle and row builder follow

Find:
````
  if (key === "Escape" && !state.modified && state.declaresEscape) {

````
Replace:
````
  if (key === "Escape" && !state.modified && state.held) return { kind: "dispatch", actionId: "canvasEscape" };
  if (key === "Escape" && !state.modified && state.declaresEscape) {

````

**`R/🧱️elements/🏛️ShellHost/⌨️gesture-keys/🟦️.ts`**

Find:
````
  readonly declaresEscape: boolean;

````
Replace:
````
  readonly held: boolean;
  readonly declaresEscape: boolean;

````

**`R/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️gesture-keys/🔣️.json`** — every occurrence (30)

Find:
````
      "declaresEscape": true,

````
Replace:
````
      "declaresEscape": true,
      "held": false,

````

**`R/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️gesture-keys/🔣️.json`** — every occurrence (1)

Find:
````
      "declaresEscape": false,

````
Replace:
````
      "declaresEscape": false,
      "held": false,

````

**`R/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️gesture-keys/🔣️.json`**

Find:
````
      "cycle": true,
      "previous": false
    },
    "expected": {
      "kind": "native"
    }
  }
]

````
Replace:
````
      "cycle": true,
      "previous": false
    },
    "expected": {
      "kind": "native"
    }
  },
  {"name": "escape held by a job leaves the armed tool armed", "state": {"key": "Escape", "modified": false, "running": false, "utility": "wall", "editable": false, "entry": false, "bound": null, "declaresEscape": true, "held": true, "declaresBack": true, "surface": false, "cycle": false, "previous": false}, "expected": {"kind": "dispatch", "actionId": "canvasEscape"}},
  {"name": "escape held by a job goes before a running gesture", "state": {"key": "Escape", "modified": false, "running": true, "utility": "wall", "editable": false, "entry": false, "bound": null, "declaresEscape": true, "held": true, "declaresBack": true, "surface": false, "cycle": false, "previous": false}, "expected": {"kind": "dispatch", "actionId": "canvasEscape"}}
]

````

**`R/🧱️elements/🏛️ShellHost/🧪️tests/⌨️gesture-keys/🟦️.test.ts`**

Find:
````
json_extract(?1,'$.previous') AS previous)
````
Replace:
````
json_extract(?1,'$.previous') AS previous, json_extract(?1,'$.held') AS held)
````

**`R/🧱️elements/🏛️ShellHost/🧪️tests/⌨️gesture-keys/🟦️.test.ts`**

Find:
````
    WHEN key='Escape' AND NOT modified AND esc AND running THEN 'dispatch:canvasEscape'

````
Replace:
````
    WHEN key='Escape' AND NOT modified AND held THEN 'dispatch:canvasEscape'
    WHEN key='Escape' AND NOT modified AND esc AND running THEN 'dispatch:canvasEscape'

````

**`R/🧱️elements/🏛️ShellHost/🧪️tests/⌨️entry-line/🟦️.tsx`**

Find:
````
declaresEscape: true, 
````
Replace:
````
declaresEscape: true, held: false, 
````

**`R/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx`** — import from the new module

Find:
````
        declaresEscape: declares("canvasEscape"),

````
Replace:
````
        declaresEscape: declares("canvasEscape"),
        held: operationEscapeHeld(),

````

**`R/🧱️elements/📐️Canvas2dHost/🧭️gumball/🟦️.tsx`** — import from the new module

Find:
````
if (event.key !== "Escape" || !gestureRef.current) return;
````
Replace:
````
if (event.key !== "Escape" || !gestureRef.current || operationEscapeHeld()) return;
````

**`R/🧱️elements/📐️Canvas2dHost/🎯️keyboard-cursor/🟦️.tsx`** — import from the new module

Find:
````
    const step = pointer && canvasKeyboardCursorStepV1(
````
Replace:
````
    if (event.key === "Escape" && operationEscapeHeld()) return false;
    const step = pointer && canvasKeyboardCursorStepV1(
````

**New file `R/🧱️elements/🗣️Interpreter/📢️operation-announcer/🟦️.ts`**
````ts
/** 📢️ Speaks the start, the long wait and the end of shown operations, and knows whether Escape is held. */
import { Announcer, announcementText, LONG_PAUSE_US, type Said } from "../../../../../🔌️plugin/⏳️operation-progress/🚦️gate/🟦️.ts";

const announcer = new Announcer();
const held = new Set<symbol>();
let region: HTMLElement | null = null;

const speak = (said: Said | null): void => {
  if (!said || typeof document === "undefined") return;
  if (!region) {
    region = document.body.appendChild(document.createElement("div"));
    region.setAttribute("aria-live", "polite");
    region.className = "sr-only";
  }
  region.textContent = announcementText(document.documentElement.lang === "de" ? "de" : "en", said);
};

/** 👁️ Call while a progress group is revealed; the returned function is its unmount. */
export function operationShown(id: string, label: string, cancelling: () => boolean): () => void {
  const tell = () => speak(announcer.seen(performance.now() * 1000, id, label, cancelling()));
  tell();
  const timer = setInterval(tell, LONG_PAUSE_US / 1000);
  return () => {
    clearInterval(timer);
    announcer.seen(performance.now() * 1000, id, label, cancelling());
    speak(announcer.gone(id));
  };
}

/** 🔚️ Call for every operation completion. */
export function operationCompleted(operation: bigint, failed: boolean): void {
  speak(announcer.completed(operation.toString(16).padStart(16, "0"), failed));
}

/** ⎋️ Call while the held marker is mounted. */
export function holdOperationEscape(): () => void {
  const token = Symbol();
  held.add(token);
  return () => void held.delete(token);
}

export const operationEscapeHeld = (): boolean => held.size > 0;
````
That `operation.toString(16)` is the id in the group key is assumed; one completion after one shown group decides it.

**`R/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx`** — import `holdOperationEscape` and `operationShown`

Find:
````
  const revealPending = useOperationRevealPending(record.key);

````
Replace:
````
  const revealPending = useOperationRevealPending(record.key);
  useEffect(() => {
    if (record.key === "framework.operations.held") return holdOperationEscape();
    if (revealPending || !OPERATION_PROGRESS_GROUP_KEY.test(record.key) || record.component.type !== "container") return;
    const id = record.key.slice("framework.operation.".length);
    return operationShown(id, record.component.label ?? "", () => [...store.getState().nodes.values()].some(node => node.key === `${record.key}.cancel` && node.disabled));
  }, [record.key, revealPending]);

````

**`R/🧱️elements/🏛️ShellHost/⚡️host-effects/📡️operation-subscriptions/🟦️.ts`**

Find:
````
        settleOperation(plugin, completion);
        applyHistoryPatch(
````
Replace:
````
        operationCompleted(completion.operation, completion.fault !== undefined);
        settleOperation(plugin, completion);
        applyHistoryPatch(
````

**`R/🧱️elements/🏛️ShellHost/⚡️host-effects/📡️operation-subscriptions/🟦️.ts`**

Find:
````
          settleOperation(entry.handle, completion);
          applyHistoryPatch(completion.historyPatch, false, { pluginId: spawned.pluginId
````
Replace:
````
          operationCompleted(completion.operation, completion.fault !== undefined);
          settleOperation(entry.handle, completion);
          applyHistoryPatch(completion.historyPatch, false, { pluginId: spawned.pluginId
````

**`R/🧱️elements/🏛️ShellHost/⚡️host-effects/📡️operation-subscriptions/🟦️.ts`**

Find:
````
        settleOperation(entry.handle, completion);
        applyHistoryPatch(completion.historyPatch, false, { pluginId: lease.pluginId
````
Replace:
````
        operationCompleted(completion.operation, completion.fault !== undefined);
        settleOperation(entry.handle, completion);
        applyHistoryPatch(completion.historyPatch, false, { pluginId: lease.pluginId
````

## Tests
- Gate: TypeScript hand check 21 passed, 0 failed (not a test run); Rust not run. Cases: grace, interval, unchanged percent, new stage, cancelling, previews, announcer, sentences EN/DE, Escape order.
- After mounting: a 1,000-step job marks at most one repaint per 100 ms and none before 150 ms; a gesture marks none; cancel removes the group with one repaint; the canvas body tree is `overlay[floating[controls, marker], surface]` with and without operations; the two new gesture rows.

## Unproven in part 1
- `cx.now_us()` in the outcome turn; an `Absolute` child above the canvas in an `Overlay` (web layout read, `📐️layout-accessibility/🟦️.tsx:100`).
- The import path of the gate from the client module; the shape of a container's `label` on the client.
- A canvas render per 100 ms for large drawings (not measured).

## Other apps
All get: no row before 150 ms, at most 10 repaints a second, one closing repaint only if shown, no live count, the announcements (web). raster (canvas, layers), process3d (3), cad, xlsx (3), sourcing, procedural and lowpoly show controls already. **pdf and bim** declare a scope but show no controls: today every checkpoint repaints the inspector, or schedule and outliner, for nothing; the gate caps that at 10 a second after 150 ms but does not stop it. Fix in the batch: drop their override, or add controls. Whether their bodies rely on those repaints for other content was not read.

## Part 2: native app (after part 1)
**When a command's reply arrives.** The guest answers a typed operation when it admits it: `📡️operation-subscriptions/🟦️.ts:24-30` (the command resolves on its first turn; the outcome comes as a completion). Natively `KernelPoolState` collects the frames of all turns of one exchange and returns them at the end (`🏊️kernel-pool/🔄️exchange-and-turn-settling/🦀️.rs:185-188,257-274`). That the reply is in the **first** native turn is not proven by reading. Smallest test: in the kernel testkit, run one resumable command and assert that the frames of its first `run_turn_once` hold `Invocation { in_reply_to: seq }` and no completion.

Today the job runs inside that exchange for up to 30 s (`🧮️kernel-core/🦀️.rs:330`), the kernel loop serves one request at a time (`🚀️turn-dispatch-and-pool-runner/🦀️.rs:497-519`) and the shell awaits it. Design, to be anchored after the test:
1. `settle_turn` returns after a continuation turn that carried a progress frame and no completion, keeping `owed` in `parked[instance]`.
2. `KernelRequest::Continue { instance }`, `KernelClient::continue_operations`.
3. The bridge queues progress and completion frames; `take_operation_publications` returns them (`🌉️program-bridge-entry/🦀️.rs:736-743`).
4. `drain_operation_publications` (`🧭️pumps/🦀️.rs:569`) calls `continue_operations` once per pump while parked.
The announcer and Escape marker need a native counterpart (the gate's Rust twin has the rules).

### First native run: check
1. Controls are painted **above** the canvas (no screen does this today).
2. The first progress appears while the job still runs.
3. Cancel and Escape act between two continuations.
4. Who else calls `run_turn` and now sees an early return.
5. Closing or switching a document during preparation frees its memory.

## Raster trace
The job does **not** read the painted scene. The command's own snapshot cannot change, so it picks there: the topmost shown image layer whose transformed rectangle holds the point, else the first asset (today: the topmost hit of any kind, then the first asset). Bound: 65,536 layers, 64 a step; above it the job refuses with `drawing.trace.too-large` (EN "This drawing has too many layers to trace." DE "Diese Zeichnung hat zu viele Ebenen zum Nachzeichnen."). The picked layer is the publication's only source (`Sources`, contract v2): changed or gone → the trace ends with `drawing.publication.source-changed`; edits elsewhere do not touch it. No running app is needed for this. A command `traceImageAt` with a factory shaped like the region job replaces the self-re-dispatching pointer command; `queue_trace_pointer`, `restart_trace_press`, the continuation fields and transients go. Vectorising stays in scene preparation.

## Preparation of large drawings
No Cancel button; Escape ignores it.
- Newer revision: already superseded, the old candidate gets `Effect::CancelJob` (`S/🧬️schema/🎬️scene/🧵️mounted/🦀️.rs:283`).
- Closing the document (instance): `begin_close` sets `cancelled` and drops candidates and pictures (`:112,330`), driven by `mounted_job_close_step` (`E/🖥️play-app/🦀️.rs:237-238`); the running job sees it at its next step (`:180`) and `close_step` frees the shell (`:328`).
- Switching to another app, surface or document (web): the predecessor is **closed**, not suspended. `useSwitchPluginAppState` hands it to `retire` (`R/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟠️switch-plugin-app/🟦️.ts:111`), whose `retireSessionInstance` closes its documents and calls `destroyApp` (`🔸️update-space-panel/🟦️.ts:95-111`); the job drive stops because the instance is closing (`R/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts:265`) and the close above frees the shell. Native: opening another file calls `destroy_app(previous)` (`🐚️Shell/…/🎬️shell-actions/🎯️dispatch-action/🌐️open.rs:119`, `📂️open.rs:75`).
- So **no edit is planned**. Not at once in one case: the switch first waits for the predecessor's running typed operations (`quiesce`, at most `SESSION_SWITCH_QUIESCE_BUDGET_MS`, `🔀️surface-switch/🟦️.ts`); preparation is not one of them but keeps running during that wait. Spawned programs in a space stay alive and on screen; they are not switched away from. Read, not run.
Progress: the job returns `Running(Some(bytes))` when the gate says so; the spawned-job lane refreshes (`🚚️handle-turn-drive/🟦️.ts:55-100,286-312`). Payload type unchecked.

# Part 3: switching documents

Planned from reading; nothing run except the state machine's hand check. Applies after part 1.

## Unsettled first
- **Settled by reading:** `createApp` revokes another instance's activation only by eviction. The loader gives every instance its own actor (`🧩️module-loader/🟦️.ts:117-119`); `activate` first runs `evictForMemoryPressure` (`🔨️modules/🎠️kernel/🎛️activation-registry/🟦️.ts:309,389-393`), which suspends the least recently used actor at the resident cap (4 to 96, `🧯️memory-pressure/🟦️.ts:27-57`), and suspending disposes it, ending its activation (`📮️shard-client/🪪️exact-activation/🟦️.ts:116-121`). The comment (`🔀️surface-switch/🟦️.ts:329`) records one measurement of that; an idle outgoing actor is the next victim, hence the pin below. **Smallest test:** at a cap of 4, keep A pinned, open four more, assert A's completion arrives.
- Memory is not bounded by force any more: ending an instance would lose the edits it still holds.
- The background save holds no lock and is never aborted: while a transfer of the person runs, no further save starts; waiting ones run afterwards, oldest first. Waiting fails only after 10 minutes, which no save explains (one is bounded to 30 s): by then transfers have run without a gap, and the person decides instead of the instance being kept unseen.
- The first keep of a never-kept document still writes it whole in one guest turn; no short step exists for it.

## Framework files of part 3
`P/♻️cancellation/🛬️lifted/👁️view/🦀️.rs`, `P/🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs`, `P/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs`, `P/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`, the two surface traits and `editor-app`, `viewer-app`; `R/🧱️elements/🏛️ShellHost/`: `🚚️outgoing-instance/` (new), `🔀️surface-switch/🟦️.ts`, `🛫️spawned-session/🟠️switch-plugin-app/🟦️.ts`, `📤️document-transfer-tabs/🔶️scope/🟦️.tsx`, `🚪️program-retirement/{🟦️.ts,🧹️unload/🟦️.tsx}`, `🗄️shell-uri-documents/🟠️close-document/🟦️.ts`, `🔒️identity-document-ports/🪪️identity-and-directory-state/🟦️.ts`, `✅️check-in-sync/🔶️host-mode/🟦️.tsx`, `🛫️spawned-session/🟦️.ts`; `R/🧱️elements/🛠️ShellHelpers/💾️saved-state/🟦️.ts`; `R/🧱️elements/🔌️PluginRuntime/{🧷️handle-contract,🧩️module-loader,🔗️channel-adapter}/🟦️.ts`; `🧰️framework/🔨️modules/🎠️kernel/🎛️activation-registry/🟦️.ts`. Draw: `E/🖥️play-app/🦀️.rs`.

## Why the switch waits, and how each thing stays protected
Two waits: `admitProgramRetirementV1` before the gate (quiesce at most 12 s, seal, **save**, ask to discard on failure; `🚪️program-retirement/🟦️.ts:16-61`, called at `switch-plugin-app:49-57`), then the gate's own `quiesce` (`surface-switch`, `SESSION_SWITCH_QUIESCE_BUDGET_MS` = 12,000), which refuses the switch as `draining`. `retireSessionInstance` itself is started, not awaited (`🔸️update-space-panel/🟦️.ts:95-111`): it closes the documents, drains the attachment lane, calls `destroyApp`.

| Protected | Today | Without the wait |
|---|---|---|
| typed operations, extension round trips | no teardown under a live actor | the instance stays alive, pinned and sealed, until `idle`; completions stay subscribed |
| unsaved edits | `persist` before the switch | the same `persist` before the successor, and again once idle; a later failure keeps the instance and tells |
| open gestures | none is committed yet | dropped with the instance; a released gesture is a running operation |
| pending publications | finished by waiting | `retireOperations`: cancels what is not committing, commits finish |
| persistence, lane | `drain` before `destroyApp` | unchanged, in `destroy`; documents are closed only then |
| undo entries | in the saved archive | saved with it |
| uploads | see the table below | |

## What a late message carries
| Message | Identity | Reaches the new document? |
|---|---|---|
| completion, progress, diagnostics, faults | subscription per (program handle, instance id), removed on switch | no; nothing arrives at all, hence the outgoing instance keeps its own subscription |
| effects, window updates | effect owner: presentation and source origin (`🗨️dialog-origin/🟦️.ts:96-101`), sealed ledger | no. Window ids are reused between instances of one app, so this check is the only guard |
| selection, history patch | plugin id and instance id | no: instance ids come from one counter (`takeNextGlobalInstanceId`) |
| notice (`showTransientNotice`) | none | only if a caller does not check the owner first; the background path uses its own text |
| document writes | attachment lane per (plugin, instance, client instance), bound to the old document | no |

## Order at the switch
1. Admission: seal, **save the finished state**, ask on failure. No wait for operations.
2. Gate: seal, create the successor. Nothing waits for pending edits.
3. `outgoing.switchAway`: `retireOutgoingInstance` releases preparation and cancels what is not committing; publish, seed, refresh go on.
4. In the background: `idle` → `persist` again → close documents, drain, `destroyApp`.

| State | Leaves when | Bound | Memory |
|---|---|---|---|
| cancelling | `sessionWorkRef` is empty for the instance | 270 s (nine attempts of 30 s, `OPERATION_SETTLE_WATCHDOG_MS`), then failed | the instance, without prepared pictures |
| committing | the same | 30 s, then failed | same |
| waiting | the person's transfers are idle and no older one saves | 10 min, then failed | same |
| draining | saved | 30 s of saving, then failed | same |
| failed | retry (waits for the work again) or discard | none: never destroyed unasked | same |
| closing | destroyed | the close ladder's bounded steps | falling |

No switch is refused and no instance is ended to make room: what is still pending there is the person's work. The number of outgoing instances is therefore bounded only by the bounds above; each counts at most its 256 MiB budget.
## Two questions, kept apart
| Kind | May the person cancel it (row, Cancel button, Escape) | May the switch end it unasked (`abandonable`, default no) |
|---|---|---|
| divide, trim, merge, crop, knife, shape builder, blob brush, outline, offset, flatten, simplify, eraser | yes | no: runs to its end |
| import, export | yes | yes, and the person is told |
| preview, shape builder faces | yes | yes, silently |
| released gesture, typed value (`input_only`) | no | no |
| a command being repeated (`🚀️program-dispatch/🟦️.ts:195-237`, `interactive-job.stale`, at most 8) | unless `input_only` | no: nothing of the instance is cancelled meanwhile |
| gesture still held | the tool's own Escape | dropped, nothing was published |

**Longer than the bound.** A divide that still runs after 270 s is not ended: the person is asked (retry waits again, discard gives the unfinished result up). The dispatch keeps the instance's work counted past its 30 s watchdog until the completion arrives.
That a cancelled job answers its completion with a fault is assumed; the test is one cancelled import on an outgoing instance.

## A repeat on the outgoing instance
- **A sealed instance accepts it** (read): a repeat calls `handleAction` directly (`📨️program-invocation/🟦️.ts:44-45`); the seal only drops effects and failures in the shell. New input cannot arrive: the old view is not mounted. No edit.
- The loop learns of the stale fault through `settleOperation`, fed by completion subscriptions that the switch removes; the outgoing instance's `listen` feeds it.
- `sessionWorkRef` stays held across all attempts (`:185`, released at `:290`), so the instance is not closed under it.
- **Saving.** "Everything stored" says nothing about an unpublished edit. Only the save before the switch skips on acknowledgement; the save after `idle` always writes.
- **Tab closed right after the switch:** an unpublished edit is only in the guest and is lost if the person confirms leaving. The unload guard stays up as long as any outgoing instance is not `closing`.
- That the runtime, not the shell's effect pass, sends a repeated edit to the store is read from the document binding living in the runtime (`🧩️module-loader/🟦️.ts:200`), not proven.

Quick switch back: the instance is unsealed and reused; while closing, the document is opened after `destroyed` (the existing `await-retirement` route). Closing the tab or app: the unload guard asks while anything but `closing` remains; a forced close loses what was never saved, as today. A second switch adds a second entry; they do not wait for each other.
Still waiting after 10 minutes: EN "“{name}” is not saved yet: other transfers have been running for 10 minutes. Retry, or discard the last changes." DE "„{name}“ ist noch nicht gespeichert: Seit 10 Minuten laufen andere Übertragungen. Erneut versuchen oder die letzten Änderungen verwerfen."
Failure message: EN "“{name}” could not be saved after you switched. Retry, or discard the last changes." DE "„{name}“ konnte nach dem Wechsel nicht gespeichert werden. Erneut versuchen oder die letzten Änderungen verwerfen."
Native: `destroy_app(previous)` runs at once (`…/🎬️shell-actions/🎯️dispatch-action/🌐️open.rs:119`, `📂️open.rs:75`): no wait, but a running operation and unsaved work are not traced. Part 2.

## What the save before the switch costs
- **It writes everything.** The guest builds the document archive (document and history) in one turn (`P/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🦀️.rs:133-164`, `resolve_ready`), the client encodes it, the backbone worker writes the file and the client reads the whole file back to compare (`📤️document-transfer-tabs/🔶️scope/🟦️.tsx:281-320`, deadline 30 s, `🗂️local-catalog/🟦️.ts:51`). Not bounded per turn; cost grows with document plus history.
- **The old document stays visible but not usable**: the admission seals it and the modal "saving" prompt covers it (`🚪️close-guard/🟦️.tsx:33-35`).
- **Short, bounded step:** an attached document whose store has acknowledged every edit needs no write; otherwise wait for the acknowledgement (at most `DOCUMENT_CLOSE_FLUSH_TIMEOUT_MS_V1` = 10 s, proportional to the unacknowledged edits) and write the archive only if it does not come. Edit below.

## Can a save leave a partial file
The save sends one message to the backbone worker, which writes only a **folder** binding (`🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts:196-206`). Aborting the shell's wait never reaches that write; the worker's request is aborted only when the document is closed, which happens after `persisted`.

| Store | Where | Abort or crash mid-write |
|---|---|---|
| folder through the dev host (web, and the wgpu web build) | `🧑‍💻dev/🔌️vite-plugins/🧱️backbone-vite-plugin/🟦️.ts:30-56`, `🗄️backbone-storage/🟦️.ts:74-101`, `📜️event-log/🟦️.ts:229-285` | a short body is refused (declared length) and fails the archive decode; the append is checksummed and synced, an interrupted last record is truncated: the previous one stays |
| native pack folder | `🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/🦀️.rs:105-122,479-487` | staged file, synced, renamed: whole old or whole new, per file; the archive goes last |
| native event log | same file `:220-245` | torn tail truncated, previous record stays |
| `file://` through the dev host | `🗄️backbone-storage/🟦️.ts:77-81` | **partial or empty possible** (`writeFileSync` in place); not reached by this save |
| browser file handle (`createWritable`), origin-private storage, download | `📤️SegmentedDownload/🟦️.ts:60-66` (exports only) | not on this path |

## A document never kept before
It is written whole, and the person sees it with what exists: the admission runs the save as a tracked transfer (`📤️document-transfer-tabs/🔶️scope/🟦️.tsx:343-355`, progress and cancel as for every transfer) under the "saving" prompt with its Cancel button (`🗄️shell-uri-documents/🟠️close-document/🟦️.ts:242-244`; Escape: `🚪️close-guard/🟦️.tsx:41`), texts EN and DE from `closeGuardTextV1`. Cancel aborts the admission, which unseals and returns no lease: the switch does not happen and the old document is as it was (`🚪️program-retirement/🟦️.ts:46-58`). Cancel acts once the guest's archive turn has returned. No edit is needed.
**Size:** an archive is at most `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` = 16 MiB (`🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts:25`, the same in `📡️spr/🧵️channel/📦️archive/🧬️schema/🦀️.rs:3`); a larger one is refused (`📁️folder/✍️write/🟦️.ts:36`).
This first save takes the person's lock. It now waits for a running transfer instead of failing, shown as a transfer of its own with Cancel (edit below).

## Uploads (traced)
| Upload | Where it lives | At a switch |
|---|---|---|
| file import into the instance | a typed operation of that instance | cancelled, or finished if committing |
| document sync to the hub | backbone worker, fed by the attachment lane | the lane is drained before `destroyApp`; the worker goes on |
| artifact creation in a space | backbone worker, owned by the document runtime | `closeDocument` cancels it (`🗄️shell-uri-documents/🟠️close-document/🟦️.ts:37`), which now happens after the outgoing instance is idle |

## Where a finished edit is at the moment of the switch
- Attached document: sent from the guest turn through the attachment lane to the backbone worker; the unload guard stays up while its status is not saved (`🚪️program-retirement/🧹️unload/🟦️.tsx`).
- Unattached document with an identity: only in the guest until saved. Therefore the existing admission still **saves before the successor is created** (without its quiesce), so a tab closed afterwards loses no finished edit. The switch waits for that save, never for an operation.
- A shell without a data folder, or a document without identity, keeps nothing today and still does not.

State machine: `R/🧱️elements/🏛️ShellHost/🚚️outgoing-instance/` (written, unmounted: TypeScript, Rust, fixture, and `🪝️use/🟦️.ts`; hand check 24 passed, 0 failed, not a test run).

## Edits
### Guest
**`P/♻️cancellation/🛬️lifted/👁️view/🦀️.rs`**

Find:
````
pub const CANCEL_TYPED_OPERATION_ACTION_ID: &str = "cancelTypedOperation";

````
Replace:
````
pub const CANCEL_TYPED_OPERATION_ACTION_ID: &str = "cancelTypedOperation";
/// 🚚️ The host switches away from this instance.
pub const RETIRE_OUTGOING_ACTION_ID: &str = "retireOutgoingInstance";

````

**`P/🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs`**

Find:
````
    /// 🛑️ Cancels one live operation by its exact identity; an unknown target is a benign no-op.

````
Replace:
````
    /// 🚚️ Cancels the abandonable long jobs of the instance; everything the person finished runs to its end, and so does a commit.
    pub async fn retire_outgoing(&mut self, meta: &ActionMeta) {
        let targets = self.operation_identities(meta);
        for (id, generation) in targets {
            let args = DslValue::object([("operationId".to_string(), DslValue::String(format!("{id:016x}"))), ("generation".to_string(), DslValue::String(format!("{generation:016x}")))]);
            let _ = self.dispatch_operation_cancellation(Some(&args), meta).await;
        }
    }

    /// 🪪️ The identity of every mounted or queued operation of the dispatching instance and actor.
    pub fn operation_identities(&self, meta: &ActionMeta) -> Vec<(u64, u64)> {
        let mut found = Vec::new();
        self.tool_operations.each_id(|id| {
            if let Some(operation) = self.tool_operations.get(id) {
                if operation.meta.instance_id == meta.instance_id && operation.meta.actor == meta.actor && A::abandonable(&operation.verb) { found.push((operation.operation.operation.0, operation.operation.generation.0)); }
            }
        });
        self.latest_wins_commands.each_id(|id| {
            if let Some(pending) = self.latest_wins_commands.get(id) {
                if pending.meta.as_ref().is_some_and(|own| own.instance_id == meta.instance_id && own.actor == meta.actor) && pending.admission.as_ref().is_some_and(|admission| A::abandonable(&admission.verb)) { found.push((pending.operation.operation.0, pending.operation.generation.0)); }
            }
        });
        found
    }

    /// 🛑️ Cancels one live operation by its exact identity; an unknown target is a benign no-op.

````

**`P/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs`** — import `ToolOperations` and `UiDirtyScope` if the file does not; apply before part 1's edit of this block

Find:
````
        if action == CANCEL_TYPED_OPERATION_ACTION_ID {

````
Replace:
````
        if action == semio_plugin_operation::RETIRE_OUTGOING_ACTION_ID {
            A::mounted_job_release(meta.instance_id);
            if args.is_some_and(|args| matches!(args, DslValue::Object(fields) if fields.iter().any(|(name, value)| name == "cancel" && *value == DslValue::Bool(true)))) {
                self.tools.retire_outgoing(meta).await;
            }
            return Ok(Some(ToolOperations::<A>::empty_result(semio_plugin_operation::RETIRE_OUTGOING_ACTION_ID, meta, Vec::new(), Vec::new(), UiDirtyScope::None).await));
        }
        if action == CANCEL_TYPED_OPERATION_ACTION_ID {

````

**`P/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`**

Find:
````
    fn mounted_job_close_step(
````
Replace:
````
    /// 🚚️ Releases what the instance prepared for showing; maintenance frees it in bounded steps.
    fn mounted_job_release(_instance_id: u32) {}
    /// ✂️ Whether this verb is a long job that leaving or Escape may cancel. Gestures, typed values and commands are not.
    fn abandonable(_verb: &str) -> bool { false }
    fn mounted_job_close_step(
````

**`P/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs`**

Find:
````
    fn mounted_job_close_step(
````
Replace:
````
    /// 🚚️ Releases what the instance prepared for showing; maintenance frees it in bounded steps.
    fn mounted_job_release(_instance_id: u32) {}
    /// ✂️ Whether this verb is a long job that leaving or Escape may cancel. Gestures, typed values and commands are not.
    fn abandonable(_verb: &str) -> bool { false }
    fn mounted_job_close_step(
````

**`P/📜️declaration/🪟️surface/👁️artifact-viewer-trait/🦀️.rs`**

Find:
````
    fn mounted_job_close_step(
````
Replace:
````
    /// 🚚️ Releases what the instance prepared for showing; maintenance frees it in bounded steps.
    fn mounted_job_release(_instance_id: u32) {}
    /// ✂️ Whether this verb is a long job that leaving or Escape may cancel. Gestures, typed values and commands are not.
    fn abandonable(_verb: &str) -> bool { false }
    fn mounted_job_close_step(
````

**`P/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs`**

Find:
````
    fn mounted_job_close_step(
````
Replace:
````
    /// 🚚️ Releases what the instance prepared for showing; maintenance frees it in bounded steps.
    fn mounted_job_release(instance_id: u32) { E::mounted_job_release(instance_id) }
    /// ✂️ Whether this verb is a long job that leaving or Escape may cancel. Gestures, typed values and commands are not.
    fn abandonable(verb: &str) -> bool { E::abandonable(verb) }
    fn mounted_job_close_step(
````

**`P/📜️declaration/🪟️surface/📖️viewer-app/🦀️.rs`**

Find:
````
    fn mounted_job_close_step(
````
Replace:
````
    /// 🚚️ Releases what the instance prepared for showing; maintenance frees it in bounded steps.
    fn mounted_job_release(instance_id: u32) { V::mounted_job_release(instance_id) }
    /// ✂️ Whether this verb is a long job that leaving or Escape may cancel. Gestures, typed values and commands are not.
    fn abandonable(verb: &str) -> bool { V::abandonable(verb) }
    fn mounted_job_close_step(
````

**`E/🖥️play-app/🦀️.rs`** — `begin_close`: `S/🧬️schema/🎬️scene/🧵️mounted/🦀️.rs:330`; the running job fails its next step (`:180`)

Find:
````
    fn mounted_job_close_step(
````
Replace:
````
    fn mounted_job_release(instance: u32) { let _ = semio_s_artifact_draw_drawing_scene_mounted::GeometryOwner::new(instance).begin_close(); }
    fn abandonable(verb: &str) -> bool { matches!(verb, "importSvg" | "importPdf" | "importImage" | "exportDocument" | "previewPathOperation" | "prepareFaces") }
    fn mounted_job_close_step(
````

**`R/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`**

Find:
````
const STALE_RETRY_LIMIT = 8;

````
Replace:
````
const STALE_RETRY_LIMIT = 8;
const repeatingCommands = new Map<string, number>();

/** 🔁️ Whether a command of this instance is being run again after another edit overtook it. */
export const isRepeatingCommandV1 = (pluginId: string, instanceId: number): boolean => (repeatingCommands.get(`${pluginId}#${instanceId}`) ?? 0) > 0;

````

**`R/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`**

Find:
````
      const lane = attempt === 0 ? undefined : await enterStaleLane(targetSession);

````
Replace:
````
      if (attempt === 1) { repeated = true; repeatingCommands.set(`${targetSession.pluginId}#${targetSession.instanceId}`, (repeatingCommands.get(`${targetSession.pluginId}#${targetSession.instanceId}`) ?? 0) + 1); }
      const lane = attempt === 0 ? undefined : await enterStaleLane(targetSession);

````

**`R/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`**

Find:
````
  try {
    for (let attempt = 0; ; attempt += 1) {

````
Replace:
````
  let repeated = false;
  try {
    for (let attempt = 0; ; attempt += 1) {

````

**`R/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`**

Find:
````
    releaseActionWork();

````
Replace:
````
    releaseActionWork();
    if (repeated) repeatingCommands.set(`${targetSession.pluginId}#${targetSession.instanceId}`, repeatingCommands.get(`${targetSession.pluginId}#${targetSession.instanceId}`)! - 1);

````

**`R/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`** — the 30 s watchdog frees the caller, not the instance: the work stays counted until the completion arrives, so no switch or close takes a running divide away

Find:
````
      task?.settle(completion);

````
Replace:
````
      task?.settle(completion);
      if (completion === null && startedOperation !== undefined) {
        const held = sessionWorkRef.current.begin(targetSession.pluginId, targetSession.instanceId, "typed-operation");
        const stop = plugin.subscribeOperationCompletions(targetSession.instanceId, late => {
          if (late.operation !== startedOperation.operation) return;
          stop();
          held();
          if (late.fault !== undefined) tellLeftOperation(core, plugin, targetSession, action.action);
        });
      }

````

**`R/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`**

Find:
````
      if (completion?.fault !== undefined) {
        const interrupted = loadInterruptionTextV1(
````
Replace:
````
      if (completion?.fault !== undefined) tellLeftOperation(core, plugin, targetSession, action.action);
      if (completion?.fault !== undefined) {
        const interrupted = loadInterruptionTextV1(
````

**`R/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`** — `isRepeatingCommandV1` of the next edit goes below; import `PluginWasmHandle` if the file does not

Find:
````
const staleLanes = new Map<string, Promise<void>>();

````
Replace:
````
const staleLanes = new Map<string, Promise<void>>();

const LEFT_OPERATION_NOTICES = {
  import: { en: "Import cancelled because you switched to another document.", de: "Import abgebrochen, weil du zu einem anderen Dokument gewechselt hast." },
  export: { en: "Export cancelled because you switched to another document.", de: "Export abgebrochen, weil du zu einem anderen Dokument gewechselt hast." },
  edit: { en: "A change in the previous document could not be saved.", de: "Eine Änderung im vorigen Dokument konnte nicht gespeichert werden." },
} as const;

/** 📣️ Tells what became of an operation of a document that was left; previews and face preparation say nothing. */
function tellLeftOperation(core: Parameters<typeof dispatchProgramAction>[0]["core"], plugin: PluginWasmHandle, session: ActiveSession, verb: string): void {
  if (!core.sealedInstancesRef.current.sealed(plugin, session.pluginId, session.instanceId) || verb === "previewPathOperation" || verb === "prepareFaces") return;
  const kind = verb.startsWith("import") ? "import" : verb.startsWith("export") ? "export" : "edit";
  core.showTransientNotice(LEFT_OPERATION_NOTICES[kind][core.uiLocaleRef.current === "de" ? "de" : "en"], kind === "edit" ? "error" : "info", `shell.outgoing.${kind}`);
}

````

### Host
**`R/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟠️switch-plugin-app/🟦️.ts`** — the shell's switch no longer waits; the gate, its fixture and its law stay as they are (the shell passes no in-place port)

Find:
````
              quiesce: async (retiring) => {
                const quiet = await quiesceSessionWorkV1(() => sessionWorkRef.current.pending(retiring.pluginId, retiring.instanceId));
                if (!quiet.settled) console.warn(`surface-switch draining ${retiring.pluginId}#${retiring.instanceId} ${sessionWorkRef.current.outstanding(retiring.pluginId, retiring.instanceId)}`);
                return quiet;
              },

````
Replace:
````
              quiesce: async () => ({ settled: true, pending: 0 }),

````

**`R/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟠️switch-plugin-app/🟦️.ts`** — the save and its discard prompt stay, before the successor is created; declare `let leaving: ProgramRetirementOwnerV1 | null = null;` in the next edit

Find:
````
retirement = await admitProgramRetirementRef.current(owners, current, prepared?.retirement);
````
Replace:
````
retirement = await admitProgramRetirementRef.current(owners, current, prepared?.retirement, true);
          leaving = owners[0] ?? null;
````

**`R/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟠️switch-plugin-app/🟦️.ts`** — import the type from `🚪️program-retirement`

Find:
````
      let retirement: ProgramRetirementLeaseV1 | null = null;

````
Replace:
````
      let retirement: ProgramRetirementLeaseV1 | null = null;
      let leaving: ProgramRetirementOwnerV1 | null = null;

````

**`R/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟠️switch-plugin-app/🟦️.ts`**

Find:
````
if (retirement === null) return retireSessionInstance(retired as ActiveSession); if (!await retirement.retire()) throw new Error("program-retirement.owner-stale"); },
````
Replace:
````
if (leaving === null) return retireSessionInstance(retired as ActiveSession); outgoingRef.current.switchAway(leaving); },
````

**`R/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟠️switch-plugin-app/🟦️.ts`** — releasing the admission unseals; the outgoing instance stays sealed

Find:
````
        retirement?.release();

````
Replace:
````
        retirement?.release();
        if (leaving !== null && outgoingRef.current.has(leaving.session)) sealedInstancesRef.current.seal(leaving.handle, leaving.session.pluginId, leaving.session.instanceId);

````

**`R/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟠️switch-plugin-app/🟦️.ts`**

Find:
````
useSwitchPluginAppState({ pluginOpInFlightRef, 
````
Replace:
````
useSwitchPluginAppState({ outgoingRef, pluginOpInFlightRef, 
````

**`R/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟠️switch-plugin-app/🟦️.ts`**

Find:
````
}: Pick<ReturnType<typeof useDocumentServicesState>, "hostMode" | "hostApp"
````
Replace:
````
}: Readonly<{ outgoingRef: { readonly current: OutgoingControllerV1<ProgramRetirementOwnerV1> } }> & Pick<ReturnType<typeof useDocumentServicesState>, "hostMode" | "hostApp"
````

**`R/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟦️.ts`**

Find:
````
useSwitchPluginAppState({ pluginOpInFlightRef: core.pluginOpInFlightRef, 
````
Replace:
````
useSwitchPluginAppState({ outgoingRef: core.outgoingRef, pluginOpInFlightRef: core.pluginOpInFlightRef, 
````

**`R/🧱️elements/🏛️ShellHost/🚪️program-retirement/🟦️.ts`**

Find:
````
current: () => boolean, work?: ProgramRetirementWorkV1) => Promise<ProgramRetirementLeaseV1 | null>;
````
Replace:
````
current: () => boolean, work?: ProgramRetirementWorkV1, background?: boolean) => Promise<ProgramRetirementLeaseV1 | null>;
````

**`R/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts`**

Find:
````
useCallback(async (requested, held, work) => {
````
Replace:
````
useCallback(async (requested, held, work, background) => {
````

**`R/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts`**

Find:
````
quiesce: async owner => (await quiesceSessionWorkV1(
````
Replace:
````
quiesce: async owner => background === true || (await quiesceSessionWorkV1(
````

**`R/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts`** — import `useOutgoingInstances` and `encodeWindowActionInvocation`; The existing close guard asks; its keep is the retry

Find:
````
  core.admitProgramRetirementRef.current = requestProgramRetirement;

````
Replace:
````
  core.admitProgramRetirementRef.current = requestProgramRetirement;
  core.outgoingRef.current = useOutgoingInstances<ProgramRetirementOwnerV1>({
    retireOperations: async owner => { await owner.handle.handleAction(owner.session.instanceId, encodeWindowActionInvocation(owner.session, { controllerId: owner.session.app.controllerId, action: "retireOutgoingInstance", args: { cancel: !isRepeatingCommandV1(owner.session.pluginId, owner.session.instanceId) } }), owner.session.viewState); },
    listen: owner => {
      const { instanceId } = owner.session;
      owner.handle.pinInstance?.(instanceId, true);
      const completions = owner.handle.subscribeOperationCompletions(instanceId, completion => core.settleOperation(owner.handle, completion));
      const faults = owner.handle.subscribeOperationFaults(instanceId, error => console.warn("outgoing instance operation failed", error));
      return () => { completions(); faults(); owner.handle.pinInstance?.(instanceId, false); };
    },
    pending: owner => core.sessionWorkRef.current.pending(owner.session.pluginId, owner.session.instanceId),
    persist: (owner, signal) => core.outgoingSaveRef.current.save(owner, signal),
    busy: () => core.outgoingSaveRef.current.busy(),
    destroy: owner => trackRetirement(async () => {
      for (const [runtimeKey, entry] of [...openDocumentSessionsRef.current]) if (entry.plugin === owner.handle && entry.session.instanceId === owner.session.instanceId) closeDocument(runtimeKey, entry.clientInstanceId);
      await core.documentAttachmentLanesRef.current.get(owner.handle)?.get(owner.session.instanceId)?.drain();
      await owner.handle.destroyApp(owner.session.instanceId);
    }),
    reuse: owner => core.sealedInstancesRef.current.unseal(owner.handle, owner.session.pluginId, owner.session.instanceId),
    tellFailure: (owner, why, retry, discard) => setClosePrompt({ runtimeKey: `${owner.session.pluginId}#${owner.session.instanceId}`, name: owner.name, phase: "confirm", failure: { code: why === "waiting" ? "program-retirement.still-waiting" : why === "running" ? "program-retirement.still-running" : "program-retirement.persistence-failed" }, onKeep: () => { setClosePrompt(null); retry(); }, onDiscard: () => { setClosePrompt(null); discard(); } }),
  });

````

**`R/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/🪪️identity-and-directory-state/🟦️.ts`** — import both from `🚚️outgoing-instance/🪝️use`

Find:
````
  const admitProgramRetirementRef = useRef<ProgramRetirementRequestV1>(async () => null);

````
Replace:
````
  const admitProgramRetirementRef = useRef<ProgramRetirementRequestV1>(async () => null);
  const outgoingRef = useRef<OutgoingControllerV1<ProgramRetirementOwnerV1>>(IDLE_OUTGOING_V1);

````

**`R/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/🪪️identity-and-directory-state/🟦️.ts`**

Find:
````
persistProgramDocumentRef, admitProgramRetirementRef, 
````
Replace:
````
persistProgramDocumentRef, admitProgramRetirementRef, outgoingRef, outgoingSaveRef, 
````

**`R/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/🪪️identity-and-directory-state/🟦️.ts`**

Find:
````
  const persistProgramDocumentRef = useRef<
````
Replace:
````
  const outgoingSaveRef = useRef<OutgoingSaveV1<ProgramRetirementOwnerV1>>({ busy: () => true, save: async () => { throw new Error("program-retirement.persistence-unavailable"); } });
  const persistProgramDocumentRef = useRef<
````

**`R/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`** — the background save takes no lock and shows no transfer, so it never refuses or delays one the person starts; a running save is never aborted, only unstarted ones wait while a transfer runs

Find:
````
  core.persistProgramDocumentRef.current = async (owner: ProgramRetirementOwnerV1, signal: AbortSignal): Promise<void> => {

````
Replace:
````
  core.outgoingSaveRef.current = {
    busy: () => transferInFlightRef.current,
    save: (owner, signal) => persistProgramDocument(owner, { signal, progress: () => {} }, false),
  };
  core.persistProgramDocumentRef.current = async (owner: ProgramRetirementOwnerV1, signal: AbortSignal): Promise<void> => {

````

**`R/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`**

Find:
````
const persistProgramDocument = async (owner: ProgramRetirementOwnerV1, task: Pick<ReturnType<typeof trackDocumentTransfer>, "signal" | "progress">): Promise<void> => {
````
Replace:
````
const persistProgramDocument = async (owner: ProgramRetirementOwnerV1, task: Pick<ReturnType<typeof trackDocumentTransfer>, "signal" | "progress">, acknowledgedSuffices = true): Promise<void> => {
````

**`R/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`** — acknowledged edits are already stored, the rule a person's close uses (`close-document:162`); import `awaitSavedV1`, `deriveSavedStateV1`, the timeout

Find:
````
      if (entries.every(entry => entry.persistence.awaiting || entry.persistenceBindings.every(browserWriteGoneV1))) return;
      const { runtimeKey, entry, expected, heldArchive } = await persistAttachedProgramDocument(
````
Replace:
````
      if (entries.every(entry => entry.persistence.awaiting || entry.persistenceBindings.every(browserWriteGoneV1))) return;
      if (acknowledgedSuffices && entries.length === 1 && await awaitSavedV1({
      saved: () => deriveSavedStateV1(core.shellStateRef.current.sync.syncStatusByDocumentId[[...core.openDocumentSessionsRef.current].find(([, open]) => open === entries[0])?.[0] ?? ""] ?? null),
      signal: task.signal, timeoutMs: DOCUMENT_CLOSE_FLUSH_TIMEOUT_MS_V1,
    }) === "flushed") {
        await core.documentAttachmentLane(owner.handle, owner.session.instanceId).drain();
        return;
      }
      const { runtimeKey, entry, expected, heldArchive } = await persistAttachedProgramDocument(
````

**`R/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`** — and close the parenthesis: the last term of that expression is unchanged

Find:
````
      return core.loadedPluginsRef.current.some(entry => entry.handle === owner.handle) && host !== null && (
````
Replace:
````
      return core.loadedPluginsRef.current.some(entry => entry.handle === owner.handle) && host !== null && (core.outgoingRef.current.has(owner.session) || 
````

**`R/🧱️elements/🏛️ShellHost/🚪️program-retirement/🧹️unload/🟦️.tsx`** — the caller passes `outgoing.unsaved()`

Find:
````
  statuses: Readonly<Record<string, ArtifactSyncStatus>>;
}>): boolean {

````
Replace:
````
  statuses: Readonly<Record<string, ArtifactSyncStatus>>;
  outgoing: boolean;
}>): boolean {

````

**`R/🧱️elements/🏛️ShellHost/🚪️program-retirement/🧹️unload/🟦️.tsx`**

Find:
````
  useBeforeUnloadGuardV1(blocked
````
Replace:
````
  useBeforeUnloadGuardV1(port.outgoing || blocked
````

**`R/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`** — quick switch back: the outgoing instance is unsealed before the route is decided

Find:
````
      for (let waited = 0; existing !== undefined && keptOpenRouteV1(
````
Replace:
````
      if (existing !== undefined) core.outgoingRef.current.switchBack(existing.session);
      for (let waited = 0; existing !== undefined && keptOpenRouteV1(
````

**`R/🧱️elements/🏛️ShellHost/✅️check-in-sync/🔶️host-mode/🟦️.tsx`** — `outgoingRef` comes from the core like `openDocumentSessionsRef`

Find:
````
statuses: syncStatusByDocumentId });
````
Replace:
````
statuses: syncStatusByDocumentId, outgoing: outgoingRef.current.unsaved() });
````

**`R/🧱️elements/🛠️ShellHelpers/💾️saved-state/🟦️.ts`**

Find:
````
"quota-exceeded", "edit-not-stored"] as const;
````
Replace:
````
"quota-exceeded", "edit-not-stored", "program-retirement.persistence-failed", "program-retirement.still-waiting", "program-retirement.still-running"] as const;
````

**`R/🧱️elements/🛠️ShellHelpers/💾️saved-state/🟦️.ts`** — the dialog already names the document

Find:
````
  "edit-not-stored": { en:
````
Replace:
````
  "program-retirement.persistence-failed": { en: "It could not be saved after you switched. Retry, or discard the last changes.", de: "Nach dem Wechsel konnte nicht gespeichert werden. Erneut versuchen oder die letzten Änderungen verwerfen." },
  "program-retirement.still-waiting": { en: "It is not saved yet: other transfers have been running for 10 minutes. Retry, or discard the last changes.", de: "Noch nicht gespeichert: Seit 10 Minuten laufen andere Übertragungen. Erneut versuchen oder die letzten Änderungen verwerfen." },
  "program-retirement.still-running": { en: "An operation you started is still running. Retry to keep waiting, or discard it.", de: "Ein von dir gestarteter Vorgang läuft noch. Erneut versuchen wartet weiter, Verwerfen bricht ihn ab." },
  "edit-not-stored": { en:
````

**`R/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`** — waits for the person's transfer under its own progress entry; either Cancel leaves the old document. Import `firstSaveStep` from `🚚️outgoing-instance`

Find:
````
    if (!beginDocumentTransferV1(transferInFlightRef)) throw new Error("program-retirement.transfer-busy");
    const task = trackDocumentTransfer(owner.name, owner.handle.pluginId), cancel = (): void => task.cancel();
    signal.addEventListener("abort", cancel, { once: true });
    if (signal.aborted) cancel();
    try {
      await persistProgramDocument(owner, task);
    } finally {
      signal.removeEventListener("abort", cancel);
      task.finish();
      transferInFlightRef.current = false;
    }

````
Replace:
````
    const task = trackDocumentTransfer(owner.name, owner.handle.pluginId), cancel = (): void => task.cancel();
    signal.addEventListener("abort", cancel, { once: true });
    if (signal.aborted) cancel();
    let locked = false;
    try {
      for (;;) {
        const next = firstSaveStep(transferInFlightRef.current, task.signal.aborted);
        if (next === "stay") throw task.signal.reason ?? new Error("program-retirement.cancelled");
        if (next === "run" && (locked = beginDocumentTransferV1(transferInFlightRef))) break;
        await new Promise<void>((resolve) => setTimeout(resolve, 100));
      }
      await persistProgramDocument(owner, task);
    } finally {
      signal.removeEventListener("abort", cancel);
      task.finish();
      if (locked) transferInFlightRef.current = false;
    }

````

### Keeping the outgoing actor resident
**`🧰️framework/🔨️modules/🎠️kernel/🎛️activation-registry/🟦️.ts`**

Find:
````
  private readonly maxResidentActors: number;

````
Replace:
````
  private readonly maxResidentActors: number;
  private readonly pinned = new Set<string>();

````

**`🧰️framework/🔨️modules/🎠️kernel/🎛️activation-registry/🟦️.ts`**

Find:
````
    while (this.residencyOrder.length >= this.maxResidentActors) {
      await this.suspend(this.residencyOrder[0]!);
    }

````
Replace:
````
    while (this.residencyOrder.length >= this.maxResidentActors) {
      const victim = this.residencyOrder.find(actorId => !this.pinned.has(actorId.split("::")[0]!));
      if (victim === undefined) return;
      await this.suspend(victim);
    }

````

**`🧰️framework/🔨️modules/🎠️kernel/🎛️activation-registry/🟦️.ts`** — give `pin` its own docstring above the one of `touch`

Find:
````
  touch(actorId: string): void {

````
Replace:
````
  pin(actorId: string, on: boolean): void {
    if (on) this.pinned.add(actorId);
    else this.pinned.delete(actorId);
  }

  touch(actorId: string): void {

````

**`R/🧱️elements/🔌️PluginRuntime/🧷️handle-contract/🟦️.ts`**

Find:
````
  readonly destroyApp: (instanceId: number) => Promise<void>;

````
Replace:
````
  readonly destroyApp: (instanceId: number) => Promise<void>;
  readonly pinInstance?: (instanceId: number, on: boolean) => void;

````

**`R/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts`**

Find:
````
    destroyApp: (instanceId) => {

````
Replace:
````
    pinInstance: (instanceId, on) => { const actorId = actorIdByInstance.get(instanceId); if (actorId) registry.pin(actorId, on); },
    destroyApp: (instanceId) => {

````

**`R/🧱️elements/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts`**

Find:
````
    pluginId,
    manifest,
    createApp: async (appId, actor) => {

````
Replace:
````
    pluginId,
    manifest,
    pinInstance: handle.pinInstance,
    createApp: async (appId, actor) => {

````
