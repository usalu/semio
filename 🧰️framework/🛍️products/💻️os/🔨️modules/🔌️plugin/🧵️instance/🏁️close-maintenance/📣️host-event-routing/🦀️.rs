//! 📣️ Borrows the mounted instance's original host-event routing owners.
use crate::{LifecycleCtx, LifecycleRef};
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_instance_dispatch::host_event_routing::{HostEventRoutingCtx, HostEventRoutingRef};
use store::{MemberFactory, ReferenceSpaceMember};

impl<'v, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X> LifecycleRef<'v, A, M, X> {
    /// 🧭️ Names the first shared command source still pending, for the silent-gate trace of a parked command; see [`Self::shared_command_source_pending`].
    pub fn shared_command_source_pending_reason(&self)->Option<&'static str>{if self.host_events.delivering{return Some("shared-source-pending:host_events.delivering")}if !self.host_events.action_delivery.terminal_is_empty(){return Some("shared-source-pending:action-delivery")}if self.host_events.routes.cache_busy(){return Some("shared-source-pending:route-cache-busy")}if self.tools.original_tool_tag_capture.is_some(){return Some("shared-source-pending:tool-tag-capture")}if self.tools.original_tool_tag_retirement.is_some(){return Some("shared-source-pending:tool-tag-retirement")}if self.tools.original_scrub_dispatch.is_some(){return Some("shared-source-pending:scrub-dispatch")}if self.tools.original_press_settlement.is_some(){return Some("shared-source-pending:press-settlement")}if self.tools.original_typing_settlement.is_some(){return Some("shared-source-pending:typing-settlement")}if self.tools.original_tool_follow.is_some(){return Some("shared-source-pending:tool-follow")}if self.original_typed_tag.is_some(){return Some("shared-source-pending:typed-tag")}if !self.original_typed_tag_close.is_empty(){return Some("shared-source-pending:typed-tag-close")}if self.original_typed_command.pending(){return Some("shared-source-pending:typed-command")}if self.original_typing.pending(){return Some("shared-source-pending:typing")}if self.original_emission.pending(){return Some("shared-source-pending:emission")}None}
    /// 🪢️ True while the tool follow is the only pending shared command source, so a parked command may retire it on its own turn; see [`Self::shared_command_source_pending`].
    pub fn shared_command_source_pending_only_follow(&self)->bool{self.tools.original_tool_follow.is_some()&&!(self.host_events.delivering||!self.host_events.action_delivery.terminal_is_empty()||self.host_events.routes.cache_busy()||self.tools.original_tool_tag_capture.is_some()||self.tools.original_tool_tag_retirement.is_some()||self.tools.original_scrub_dispatch.is_some()||self.tools.original_press_settlement.is_some()||self.tools.original_typing_settlement.is_some()||self.original_typed_tag.is_some()||!self.original_typed_tag_close.is_empty()||self.original_typed_command.pending()||self.original_typing.pending()||self.original_emission.pending())}
    pub fn shared_command_source_pending(&self)->bool{self.host_events.delivering||!self.host_events.action_delivery.terminal_is_empty()||self.host_events.routes.cache_busy()||self.tools.original_tool_tag_capture.is_some()||self.tools.original_tool_tag_retirement.is_some()||self.tools.original_scrub_dispatch.is_some()||self.tools.original_press_settlement.is_some()||self.tools.original_typing_settlement.is_some()||self.tools.original_tool_follow.is_some()||self.original_typed_tag.is_some()||!self.original_typed_tag_close.is_empty()||self.original_typed_command.pending()||self.original_typing.pending()||self.original_emission.pending()}

    pub fn host_event_routing_ref(&self) -> HostEventRoutingRef<'v, A> {
        HostEventRoutingRef { host_events: self.host_events, original_host_event_command: self.original_host_event_command, original_host_event_scope: self.original_host_event_scope, original_command_scope: self.original_command_scope }
    }
}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X> LifecycleCtx<'_, A, M, X> {
    pub fn host_event_routing_ctx(&mut self) -> HostEventRoutingCtx<'_, A> {
        let shared_pending = self.shared().shared_command_source_pending();
        HostEventRoutingCtx { host_events: &mut *self.host_events, tools: &mut *self.tools, stores: &mut *self.stores, original_host_event_command: &mut *self.original_host_event_command, original_host_event_scope: &mut *self.original_host_event_scope, original_command_scope: &mut *self.original_command_scope, shared_pending }
    }
}
