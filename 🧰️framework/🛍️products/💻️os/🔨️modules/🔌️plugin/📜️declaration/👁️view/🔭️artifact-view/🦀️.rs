//! 🔭️ The read-only view of an app document, the pending view of a poll and the materialized snapshot, history and undo reads of the view. See [`super`].

use super::*;
use semio_plugin_operation::ArtifactOperationProgress;
use semio_plugin_window_config::WindowConfigBorrow;

/// 🧾️ Read-only view of an app's document handed to `ArtifactApp::handle_action`/`render`:
/// the materialized snapshot plus the history metadata (checkpoints/alternatives/undo state)
/// derived from the owning {@link VcsArtifactApp}'s persistent {@link ArtifactStore}.
pub struct ArtifactView<'a, P> {
    pub snapshot: &'a P,
    pub history: &'a HistoryView,
    /// 🧸️ Read access to this document's OWNED CHILDREN, each of which is its own envelope with
    /// its own `ArtifactVcs` history (never an inline subtree). See {@link ChildContentView}.
    pub children: ChildContentView,
    pub(super) operation: Option<AppOperationContext>,
    pub(super) render_operation: Option<AppRenderOperationContext>,
    committed_render_snapshot: Option<u64>,
    pub(super) parent_document_id: Option<&'a str>,
    snapshot_read: std::sync::Mutex<Option<store::os_store::snapshot_read::SnapshotRead<P>>>,
    tool_run: Option<ToolRunView>,
    original_tool_run:Option<semio_framework_tool_run_presentation::ToolRunView<'a>>,
    tool_run_poll:Option<crate::ToolRunPollView<'a>>,
    streamed_transaction_tool:Option<&'a str>,
    operations: &'a [ArtifactOperationProgress],
    linked_window_config: Option<&'a WindowConfigSnapshot>,
    linked_window_transient: Option<&'a WindowTransientSnapshot>,
    provisional_generation: u64,
    instance: Option<ArtifactInstanceOperationOwnerHandle>,
}

/// 🧵️ A poll borrows original committed inputs without materializing a renderer history projection.
 pub struct ArtifactPendingView<'a,P>{pub snapshot:&'a P,pub children:&'a ChildContentView,pub(super) render_operation:AppRenderOperationContext,pub(super) parent_document_id:&'a str,snapshot_read:std::sync::Mutex<Option<store::os_store::snapshot_read::SnapshotRead<P>>>,committed_incarnation:Option<u64>,tool_run:Option<crate::ToolRunPollView<'a>>,provisional_generation:u64,peer_overlay:u64,observed_at_us:Option<u64>,window_config:Option<WindowConfigBorrow<'a>>,instance:&'a ArtifactInstanceOperationOwnerHandle}

fn exact_pending_incarnation<T: ?Sized>(snapshot:&T,source:Option<&T>,incarnation:Option<u64>)->Option<u64>{incarnation.filter(|_|source.is_some_and(|source|std::ptr::eq(source,snapshot)))}

 impl<'a,P> ArtifactPendingView<'a,P>{
 /// 🌱️ Binds the original store, admitted read and live run for one mounted poll.
 pub fn new(snapshot:&'a P,children:&'a ChildContentView,render_operation:AppRenderOperationContext,parent_document_id:&'a str,snapshot_read:Option<store::os_store::snapshot_read::SnapshotRead<P>>,tool_run:Option<crate::ToolRunPollView<'a>>,provisional_generation:u64,instance:&'a ArtifactInstanceOperationOwnerHandle)->Self{Self{snapshot,children,render_operation,parent_document_id,snapshot_read:std::sync::Mutex::new(snapshot_read),committed_incarnation:None,tool_run,provisional_generation,peer_overlay:0,observed_at_us:None,window_config:None,instance}}
 /// 🪪️ Binds the mounted incarnation only for the exact leased committed source.
 pub fn with_committed_incarnation(mut self,incarnation:Option<u64>)->Self{let source=self.snapshot_read.get_mut().ok().and_then(|read|read.as_ref()).and_then(|read|read.try_get());self.committed_incarnation=exact_pending_incarnation(self.snapshot,source,incarnation);self}
 /// 🪪️ Borrows the incarnation of the exact committed leased source.
 pub fn committed_incarnation(&self)->Option<u64>{self.committed_incarnation}
 pub fn render_operation(&self)->AppRenderOperationContext{self.render_operation}
 pub fn parent_document_id(&self)->&str{self.parent_document_id}
 pub fn instance(&self)->&ArtifactInstanceOperationOwnerHandle{self.instance}
 pub fn provisional_generation(&self)->u64{self.provisional_generation}
 /// 👥️ Binds the app's fingerprint of what its peers' presence lays over the document.
 pub fn with_peer_overlay(mut self,fingerprint:u64)->Self{self.peer_overlay=fingerprint;self}
 /// 👥️ The fingerprint of the peers' overlay as of this poll: a derived view owes a fresh evaluation whenever it moves.
 pub fn peer_overlay(&self)->u64{self.peer_overlay}
 /// 🕰️ Binds the time observed by the mounted polling turn.
 pub fn with_observed_at_us(mut self,observed_at_us:Option<u64>)->Self{self.observed_at_us=observed_at_us;self}
 /// ⏱️ Lends the mounted turn's clock observation when available.
 pub fn observed_at_us(&self)->Option<u64>{self.observed_at_us}
 /// 🪟️ Binds the addressed window's original configuration borrow for this poll.
 pub fn with_window_config(mut self,window_config:Option<WindowConfigBorrow<'a>>)->Self{self.window_config=window_config;self}
 /// 🗝️ Lends the addressed original window partition without copying it.
 pub fn window_config(&self)->Option<&WindowConfigBorrow<'a>>{self.window_config.as_ref()}
 pub fn tool_run(&self)->Option<crate::ToolRunPollView<'a>>{self.tool_run}
 pub fn source_version(&self)->semio_framework_value_registry::fixed_request_owners::RequestSourceVersion{semio_framework_value_registry::fixed_request_owners::RequestSourceVersion{base_revision:self.render_operation.base_revision.0,generation:self.render_operation.generation.0,canonical_revision:self.render_operation.canonical_base_revision}}
 pub fn take_snapshot_read(&self)->Result<store::os_store::snapshot_read::SnapshotRead<P>,Fault>{let mut owner=self.snapshot_read.try_lock().map_err(|_|plugin_sdk_fault("original poll snapshot-read lease is busy"))?;owner.take().ok_or_else(||plugin_sdk_fault("original poll has no admitted snapshot-read lease"))}
 }

impl<'a, P> ArtifactView<'a, P> {
    /// 🏗️ A view over a document with no composed children — the overwhelming majority, and the
    /// shape every leaf app and test uses. Prefer this over a struct literal: lane views grow
    /// over time, and a constructor absorbs that growth without touching every call site.
    pub fn new(snapshot: &'a P, history: &'a HistoryView) -> Self {
        Self { snapshot, history, children: ChildContentView::EMPTY, operation: None, render_operation: None, committed_render_snapshot: None, parent_document_id: None, snapshot_read: std::sync::Mutex::new(None), tool_run: None, original_tool_run:None,tool_run_poll:None,streamed_transaction_tool:None, operations: &[], linked_window_config: None, linked_window_transient: None, provisional_generation: 0, instance: None }
    }

    /// 🪪️ Synchronous retained-worker view bound to one exact admitted operation.
    pub fn with_operation(snapshot: &'a P, history: &'a HistoryView, operation: AppOperationContext) -> Self {
        Self {
            snapshot,
            history,
            children: ChildContentView::EMPTY,
            operation: Some(operation),
            render_operation: None,
            committed_render_snapshot: None,
            parent_document_id: None,
            snapshot_read: std::sync::Mutex::new(None),
            tool_run: None, original_tool_run:None,tool_run_poll:None,streamed_transaction_tool:None,
            operations: &[], linked_window_config: None, linked_window_transient: None,
            provisional_generation: 0,
            instance: None,
        }
    }

    /// 🧩️ App-side composing view for retained command work, which observes its children through
    /// [`ArtifactOwnedToolJobContext::children`] rather than through a host render pass and so
    /// carries no render identity. Synchronous on purpose: it only moves owned fields.
    pub fn with_children(snapshot: &'a P, history: &'a HistoryView, children: ChildContentView) -> Self {
        Self { snapshot, history, children, operation: None, render_operation: None, committed_render_snapshot: None, parent_document_id: None, snapshot_read: std::sync::Mutex::new(None), tool_run: None, original_tool_run:None,tool_run_poll:None,streamed_transaction_tool:None, operations: &[], linked_window_config: None, linked_window_transient: None, provisional_generation: 0, instance: None }
    }

    /// 🪪️ Binds a composing retained view to the exact admitted operation it runs under, so its handlers mint ids
    /// and tool transactions from the admission's authoring seed exactly like a leaf view bound by `with_operation`.
    pub fn bound_to_operation(mut self, operation: AppOperationContext) -> Self {
        self.operation = Some(operation);
        self
    }

    /// 🏗️ A view over a composing document, wired to its live child stores AND to the identity the
    /// live revision is observed under. Every host entry point that hands an app a composing view —
    /// `render`, `pending_effects`, `window_engagements`, `window_measures`, `tool_measures`,
    /// `context_menu`, `interaction_topology`, `export_media`, `media_fingerprint` — goes through
    /// here, so [`ArtifactView::render_operation`] is total on the host and an app that leases a
    /// per-instance session off it (puzzle 3d's `puzzle3d_view_session_key`) never runs cold.
    pub async fn with_render_context(snapshot: &'a P, history: &'a HistoryView, children: ChildContentView, render_operation: AppRenderOperationContext, parent_document_id: &'a str, snapshot_read: Option<store::os_store::snapshot_read::SnapshotRead<P>>) -> Self {
        Self {
            snapshot,
            history,
            children,
            operation: None,
            render_operation: Some(render_operation),
            committed_render_snapshot: None,
            parent_document_id: Some(parent_document_id),
            snapshot_read: std::sync::Mutex::new(snapshot_read),
            tool_run: None, original_tool_run:None,tool_run_poll:None,streamed_transaction_tool:None,
            operations: &[], linked_window_config: None, linked_window_transient: None,
            provisional_generation: 0,
            instance: None,
        }
    }

    /// 🔮️ Binds the mounted instance this view belongs to, whose handle owns the instance's derived-state sessions.
    pub fn with_instance(mut self, instance: ArtifactInstanceOperationOwnerHandle) -> Self {
        self.instance = Some(instance);
        self
    }

    /// 🔮️ The mounted instance this view belongs to, `None` for a view no instance hosts (a fixture, a one-shot read).
    pub fn instance(&self) -> Option<&ArtifactInstanceOperationOwnerHandle> {
        self.instance.as_ref()
    }

    /// ⏯️ Binds the tool run this document instance shows; `snapshot` is then committed ⊕ provisional.
    pub fn with_tool_run(mut self, tool_run: Option<ToolRunView>) -> Self {
        self.tool_run = tool_run;
        self
    }

    /// ⏯️ The run whose provisional entities render with the `provisional` style token and stay
    /// out of interaction topology (contract §4.1 layer 1).
    pub fn tool_run(&self) -> Option<&ToolRunView> {
        self.tool_run.as_ref()
    }

    /// 🎟️ Hands the bound run back so its owned payload storage can be retired explicitly instead of dropped live; test-only.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn take_tool_run(&mut self) -> Option<ToolRunView> {
        self.tool_run.take()
    }

    /// 🔢️ Binds the instance's continuous-tool overlay generation, which moves on every tick, release and zero-trace
    /// abort of an open press or typing run.
    pub fn with_provisional_generation(mut self, generation: u64) -> Self {
        self.provisional_generation = generation;
        self
    }

    /// 🔢️ The continuous-tool overlay generation as of this view: a derived view (a preview) whose input follows the
    /// open transactions (`ArtifactOwnedToolJobContext::provisional`) owes a fresh evaluation whenever it moves, even
    /// when no edit landed (a zero-trace abort).
    pub fn provisional_generation(&self) -> u64 {
        self.provisional_generation
    }

    /// ⏳️ Current local command work; observation never enters artifact history.
    /// 🔗️ Borrows the app-selected peer window for this render.
    pub fn linked_window_config(&self) -> Option<&'a WindowConfigSnapshot> { self.linked_window_config }

    /// 🪟️ Attaches a captured peer window without changing the addressed window.
    pub fn with_linked_window_config(mut self, window: Option<&'a WindowConfigSnapshot>) -> Self { self.linked_window_config = window; self }

    /// 🫧️ Borrows the declared linked window's transient without replacing the body window's transient.
    pub fn linked_window_transient(&self) -> Option<&'a WindowTransientSnapshot> { self.linked_window_transient }

    /// 🪟️ Attaches a captured linked transient to the document view.
    pub fn with_linked_window_transient(mut self, window: Option<&'a WindowTransientSnapshot>) -> Self { self.linked_window_transient = window; self }

    pub fn operations(&self) -> &[ArtifactOperationProgress] {
        self.operations
    }

    pub fn with_operations(mut self, operations: &'a [ArtifactOperationProgress]) -> Self {
        self.operations = operations;
        self
    }

    /// 🎯️ Borrows a real typed child under this same original parent read and canonical operation revision.
    pub fn child_editor_read<S: pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot + ::semio_os_kernel::StoreState>(&self,key:crate::child_view::MemberKeyRef<'_>)->Result<crate::child_view::child_editor::read::ChildEditorRead<'_,S>,Fault>{let(parent,revision)=if let Some(operation)=self.operation.as_ref(){if self.parent_document_id.is_some_and(|parent|parent!=operation.parent_document_id){return Err(plugin_sdk_fault("child editor parent identity differs from original command"));}(operation.parent_document_id.as_str(),&operation.canonical_base_revision)}else if let Some(operation)=self.render_operation.as_ref(){(self.parent_document_id.ok_or_else(||plugin_sdk_fault("child editor requires its real parent artifact identity"))?,&operation.canonical_base_revision)}else{return Err(plugin_sdk_fault("child editor requires an original parent command or render operation"));};self.children.editor_read_at(key,self.snapshot as*const P as usize,parent,revision)}

    /// 🪪️ Returns the actual public job authority for command handlers.
    pub fn operation(&self) -> Result<&AppOperationContext, Fault> {
        self.operation.as_ref().ok_or_else(|| plugin_sdk_fault("the artifact view is not bound to a public command operation"))
    }

    /// 🎟️ Returns the original explicitly admitted command or render maintenance authority.
    pub fn retained_grant(&self)->Result<RetainedCloneGrant,Fault>{
        if let Some(operation)=&self.operation{return Ok(operation.retained);}
        if let Some(operation)=self.render_operation{return Ok(operation.mounted_policy.maintenance);}
        Err(plugin_sdk_fault("artifact view has no original admitted retained authority"))
    }

    /// 🪪️ Optional form for render/test-only views which do not enter command authority.
    pub fn operation_optional(&self) -> Option<&AppOperationContext> {
        self.operation.as_ref()
    }

    /// 🎨️ Returns the immutable identity observed by a live render/refresh pass.
    /// 🪞️ Lends the actual render operation metadata to bounded source readers without copying its context.
    pub fn render_operation_ref(&self)->Option<&AppRenderOperationContext>{self.render_operation.as_ref()}

    pub fn render_operation(&self) -> Option<AppRenderOperationContext> {
        self.render_operation
    }

    /// 🔐️ Binds the view to the committed source if its snapshot comes from that exact root.
    pub fn with_committed_render_snapshot(mut self, incarnation: Option<u64>) -> Self {
        self.committed_render_snapshot = incarnation.filter(|_| self.render_operation.is_some());
        self
    }

    /// 🪪️ Returns the replacement epoch only for this exact committed mounted snapshot.
    pub fn committed_document_incarnation(&self) -> Option<u64> { self.committed_render_snapshot }

    /// 🪪️ Supplies command-readable revision authority for a view of the committed source.
    pub fn committed_render_operation(&self) -> Option<AppRenderOperationContext> {
        self.render_operation.filter(|_| self.committed_render_snapshot.is_some())
    }

    /// 🧾️ Returns the exact live store envelope id bound to this host render pass.
    pub fn parent_document_id(&self) -> Option<&str> {
        self.parent_document_id.as_deref()
    }

    /// 🧵️ Transfers the one registered immutable snapshot-read lease to a retained worker
    /// owner. Contention and a second take fail closed without cloning the underlying snapshot.
    pub fn take_snapshot_read(&self) -> Result<store::os_store::snapshot_read::SnapshotRead<P>, Fault> {
        let mut owner = self.snapshot_read.try_lock().map_err(|_| plugin_sdk_fault("the live snapshot-read lease is busy"))?;
        owner.take().ok_or_else(|| plugin_sdk_fault("the artifact view has no transferable live snapshot-read lease"))
    }
}

impl<'a,P> ArtifactView<'a,P>{
 /// 🪟️ Borrows the original immutable presentation pages for this mounted render without materializing metadata or result bytes.
 pub fn with_original_tool_run(mut self,view:Option<semio_framework_tool_run_presentation::ToolRunView<'a>>)->Self{self.original_tool_run=view;self}
 /// 🔎️ Reads the same retained presentation that the native tick receiver published.
 pub fn original_tool_run(&self)->Option<semio_framework_tool_run_presentation::ToolRunView<'_>>{self.original_tool_run}
 /// 🧭️ Binds the scalar identity of the run this window shows, which the ledger holds from `starting` on, before any presentation is published.
 pub fn with_tool_run_poll(mut self,view:Option<crate::ToolRunPollView<'a>>)->Self{self.tool_run_poll=view;self}
 /// 🌊️ Binds the active streamed transaction tool borrowed from the original store.
 pub fn with_streamed_transaction_tool(mut self,tool:Option<&'a str>)->Self{self.streamed_transaction_tool=tool;self}
 /// 🔎️ Borrows the active streamed transaction tool, if one is open.
 pub fn streamed_transaction_tool(&self)->Option<&str>{self.streamed_transaction_tool}
 /// 🧭️ The tool id, identity and state of the run this window shows from the moment the ledger admits it (`📋️tool-run-contract.md` §5 W1-F): run controls such as abort bind to it, the presentation is [`Self::original_tool_run`].
 pub fn tool_run_poll(&self)->Option<crate::ToolRunPollView<'_>>{self.tool_run_poll}
}

#[cfg(test)]
#[path = "🧪️incarnation/🦀️.rs"]
mod incarnation_tests;
