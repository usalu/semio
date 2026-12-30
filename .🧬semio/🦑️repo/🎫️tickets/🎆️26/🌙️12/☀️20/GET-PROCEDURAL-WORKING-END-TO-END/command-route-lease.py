"""🎟️ Gives the command scope lease a route (command, reply, intent, resume) so lanes that share one reactor caller queue for the one typed command source: command-route-lease.py <tree>... ; refuses a tree whose text differs."""
import sys
P = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
ROUTING, BUILDERS, APP, TERMINAL = (P + "🧵️instance/" + part + "/🦀️.rs" for part in ("📨️dispatch/📥️staging/📣️host-event-routing", "📥️staging/🏗️ctx-builders", "🔌️plugin-app-impl", "🏁️close-maintenance/🔒️close-terminal"))
CX = "cx:&semio_framework_job::StepContext<'_>"
EDITS = {
 ROUTING: [
  ("/// 🪪️ The original caller binding with its decoder and retirement recipient identities: one lane of the reactor.\npub type LeaseKey=(semio_framework_job::OriginalSourceBinding,(semio_framework_value::retained_clone::NativeAllocationIdentity,u64));",
   "/// 🪪️ The original caller binding with its decoder and retirement recipient identities: one lane of the reactor.\npub type LeaseLane=(semio_framework_job::OriginalSourceBinding,(semio_framework_value::retained_clone::NativeAllocationIdentity,u64));\n/// 🛤️ Which receiver of one reactor lane dispatches: all share the actor's one typed command source, so each queues for the lease under its own route.\n#[derive(Clone,Copy,Debug,PartialEq,Eq)]\npub enum CommandRoute{Command,Reply,Intent,Resume}\n/// 🎫️ One route of one reactor lane.\npub type LeaseKey=(LeaseLane,CommandRoute);"),
  ("fn key(cx:&semio_framework_job::StepContext<'_>)->Option<LeaseKey>{cx.native_receiving_identity().map(|decoder|(semio_framework_job::OriginalSourceBinding::borrow(cx),decoder))}",
   "fn lane(cx:&semio_framework_job::StepContext<'_>)->Option<LeaseLane>{cx.native_receiving_identity().map(|decoder|(semio_framework_job::OriginalSourceBinding::borrow(cx),decoder))}\n fn key(route:CommandRoute,cx:&semio_framework_job::StepContext<'_>)->Option<LeaseKey>{Self::lane(cx).map(|lane|(lane,route))}"),
  ("/// 🔐️ True while this caller holds the lease.\n pub fn owns(&self,cx:&semio_framework_job::StepContext<'_>)->bool{Self::key(cx).is_some_and(|key|self.holds(key))}",
   "/// 🔐️ True while any route of this caller holds the lease.\n pub fn owns(&self,cx:&semio_framework_job::StepContext<'_>)->bool{Self::lane(cx).is_some_and(|lane|self.holder.is_some_and(|key|key.0==lane))}\n /// 🛤️ True while exactly this route of this caller holds the lease.\n pub fn owns_route(&self,route:CommandRoute,cx:&semio_framework_job::StepContext<'_>)->bool{Self::key(route,cx).is_some_and(|key|self.holds(key))}"),
  ("/// ⏳️ True while this caller is queued for the lease.\n pub fn waits(&self,cx:&semio_framework_job::StepContext<'_>)->bool{Self::key(cx).is_some_and(|key|self.queued(key))}\n /// 🔓️ Releases the lease held or awaited by this caller; returns whether anything changed.",
   "/// ⏳️ True while any route of this caller is queued for the lease.\n pub fn waits(&self,cx:&semio_framework_job::StepContext<'_>)->bool{Self::lane(cx).is_some_and(|lane|self.waiters.iter().flatten().any(|key|key.0==lane))}\n /// 🛤️ Releases the lease held or awaited by one route of this caller; its other routes keep their place.\n pub fn release_route(&mut self,route:CommandRoute,cx:&semio_framework_job::StepContext<'_>)->bool{Self::key(route,cx).is_some_and(|key|self.leave_if_idle(key,false))}\n /// 🔓️ Releases the lease held or awaited by every route of this caller; returns whether anything changed."),
  ("  Self::key(cx).is_some_and(|key|self.leave_if_idle(key,command_source_pending))",
   "  Self::lane(cx).is_some_and(|lane|[CommandRoute::Command,CommandRoute::Reply,CommandRoute::Intent,CommandRoute::Resume].into_iter().fold(false,|changed,route|self.leave_if_idle((lane,route),command_source_pending)||changed))"),
  ("/// 🎟️ True once this caller holds the lease; see [`Lease::arbitrate`].\n pub fn claim(&mut self,pending:bool,", "/// 🎟️ True once this route of this caller holds the lease; see [`Lease::arbitrate`].\n pub fn claim(&mut self,route:CommandRoute,pending:bool,"),
  ("let Some(key)=Self::key(cx)else{bind_decoder", "let Some(key)=Self::key(route,cx)else{bind_decoder"),
  ("pub fn claim_original_command_scope(&mut self,cx:&mut semio_framework_job::StepContext<'_>)", "pub fn claim_original_command_scope(&mut self,route:CommandRoute,cx:&mut semio_framework_job::StepContext<'_>)"),
  ("self.original_command_scope.claim(pending,cx)", "self.original_command_scope.claim(route,pending,cx)"),
  ("pub fn capture_original_host_event_route(&mut self,meta:", "pub fn capture_original_host_event_route(&mut self,route:CommandRoute,meta:"),
  ("if !self.claim_original_command_scope(cx)?{let reason=match CommandLease::key(cx)", "if !self.claim_original_command_scope(route,cx)?{let reason=match CommandLease::key(route,cx)"),
  ("if let Some(key)=CommandLease::key(cx){semio_framework_job::StepLedger", "if let Some(key)=CommandLease::key(route,cx){semio_framework_job::StepLedger"),
 ],
 BUILDERS: [
  ("pub fn capture_command_host_event_route(&mut self,meta:", "pub fn capture_command_host_event_route(&mut self,route:semio_plugin_instance_dispatch::host_event_routing::CommandRoute,meta:"),
  (".capture_original_host_event_route(meta,cx)?", ".capture_original_host_event_route(route,meta,cx)?"),
 ],
 TERMINAL: [
  ("pub fn settle_command_lease<T>(&mut self, result:", "pub fn settle_command_lease<T>(&mut self, route: semio_plugin_instance_dispatch::host_event_routing::CommandRoute, result:"),
  ("self.shared().command_lease_release_ready(cx) {\n            self.original_command_scope.release(cx);", "self.shared().command_lease_release_ready(cx) {\n            self.original_command_scope.release_route(route,cx);"),
 ],
}
def app(text):
    use = "semio_plugin_instance_dispatch::host_event_routing::CommandRoute"
    text = one(text, "claim_original_command_scope(cx)?{return Ok(())}", f"claim_original_command_scope({use}::Resume,cx)?{{return Ok(())}}")
    text = one(text, "!self.original_typed_command.pending(){self.original_command_scope.release(cx);}", f"!self.original_typed_command.pending(){{self.original_command_scope.release_route({use}::Resume,cx);}}")
    parts, route = [], None
    for line in text.split("\n"):
        for name, kind in (("handle_action(", "Command"), ("handle_action_invocation(", "Command"), ("handle_response_action(", "Reply"), ("handle_command(", "Command"), ("handle_command_frame(", "Command"), ("handle_intent_frame(", "Intent")):
            if "async fn " + name in line: route = f"{use}::{kind}"
        if route:
            line = line.replace("self.capture_command_host_event_route(", f"self.capture_command_host_event_route({route},").replace(".settle_command_lease(&outcome,cx)", f".settle_command_lease({route},&outcome,cx)")
            line = line.replace("let outcome=match self.original_typed_command.refused_turn(cx){", f"let outcome=match if self.original_command_scope.owns_route({route},cx){{self.original_typed_command.refused_turn(cx)}}else{{None}}{{")
        parts.append(line)
    text = "\n".join(parts)
    assert text.count("capture_command_host_event_route(semio") == 6 and text.count("settle_command_lease(semio") == 6 and text.count("owns_route(semio") in (0, 2), "routes"
    return text
def one(text, old, new):
    assert text.count(old) == 1, (text.count(old), old[:90])
    return text.replace(old, new)
for tree in sys.argv[1:]:
    done = {}
    for file, edits in EDITS.items():
        text = open(f"{tree}/{file}", encoding="utf-8").read()
        for old, new in edits: text = one(text, old, new)
        done[file] = text
    done[APP] = app(open(f"{tree}/{APP}", encoding="utf-8").read())
    for file, text in done.items(): open(f"{tree}/{file}", "w", encoding="utf-8").write(text)
    print("done", tree)
