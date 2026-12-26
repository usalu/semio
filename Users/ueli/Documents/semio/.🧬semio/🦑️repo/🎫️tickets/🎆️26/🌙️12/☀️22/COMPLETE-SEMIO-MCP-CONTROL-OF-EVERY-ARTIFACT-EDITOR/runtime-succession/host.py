#!/usr/bin/env python3
"""🤝️ Host half of actor succession. Usage: host.py live|copy|gateway [--check] (checks every anchor before writing)."""
import os, sys

ROOT = "/Users/ueli/Documents/semio"
if len(sys.argv) not in (2, 3) or sys.argv[1] not in ("live", "copy", "gateway") or sys.argv[2:] not in ([], ["--check"]):
    sys.exit("usage: host.py live|copy|gateway [--check]")
BASE = {"live": ROOT, "copy": ROOT + "/.cache/native-mcp/src", "gateway": ROOT + "/.cache/native-mcp/gateway-src"}[sys.argv[1]]
P = "🧰️framework/🛍️products/💻️os/🔨️modules/"
TREASURY = P + "🔌️plugin/🖥️host/🔔️wake/📃️policy/🦀️.rs"
OPERATION = P + "🔌️plugin/🖥️host/🔔️wake/📃️policy/📥️operation/🦀️.rs"
GUEST = P + "🔌️plugin/🖥️host/🔔️wake/📃️policy/📥️operation/🪙️guest/🦀️.rs"
ROOTING = P + "🔌️plugin/🖥️host/🔔️wake/🎟️root/🦀️.rs"
POLL = P + "🔌️plugin/🖥️host/🔁️poll/🦀️.rs"
SESSION = P + "🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs"
NATIVE = P + "🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️native-poll/🦀️.rs"
TURNS = P + "🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️exchange-turns/🦀️.rs"

EDITS = {
    ROOTING: [
        ("ready:bool,fuel_remaining:u64,execution_fuel_remaining:u64}", "ready:bool,fuel_remaining:u64,execution_fuel_remaining:u64,issued_grant:RetainedCloneGrant}"),
        ("execution_fuel_remaining:policy.operation_execution_fuel})}", "execution_fuel_remaining:policy.operation_execution_fuel,issued_grant:total_grant})}"),
        (""" pub fn policy(&self)->GuestRelayRootPolicy{self.policy}
""",
         """ pub fn policy(&self)->GuestRelayRootPolicy{self.policy}
 /// 🌓️ Whether more than half of the work, execution work or any retained currency of this root is used.
 pub fn below_half(&self)->bool{let(left,whole)=(self.grant_remaining,self.issued_grant);self.fuel_remaining<self.policy.operation_fuel/2||self.execution_fuel_remaining<self.policy.operation_execution_fuel/2||left.maximum_items<whole.maximum_items/2||left.maximum_copy_bytes<whole.maximum_copy_bytes/2||left.maximum_capacity_bytes<whole.maximum_capacity_bytes/2||left.maximum_release_bytes<whole.maximum_release_bytes/2}
 /// 🔁️ Gives the root's own Source a whole new stock between turns; identity, clock and absolute deadline stay. A single turn
 /// stays bounded by the turn fuel and every command by its deadline, so no lifetime total is needed against a runaway.
 pub fn renew(&mut self,successor:u64)->Result<(),ValueError>{
  if self.scope.is_some()||!self.ready{return Err(refusal("original Host root cannot renew under a held scope"))}
  self.context.adopt_succession(semio_framework_actor::OriginalActorSuccession{operation:self.policy.operation,generation:self.policy.generation,epoch:0,successor,grant:self.issued_grant,fuel:self.policy.operation_fuel})?;
  self.grant_remaining=self.issued_grant;self.fuel_remaining=self.policy.operation_fuel;self.execution_fuel_remaining=self.policy.operation_execution_fuel;Ok(())
 }
"""),
    ],
    TREASURY: [
        ("next_epoch:u64,held:Option<GuestRelayDriverTurnGrant>,", "next_epoch:u64,guest_epoch:Option<u64>,held:Option<GuestRelayDriverTurnGrant>,"),
        ("next_epoch:1,held:None,settled:None}}", "next_epoch:1,guest_epoch:None,held:None,settled:None}}"),
        (""" fn issue_guest_epoch(&mut self)->Result<u64,ValueError>{if self.held.is_some(){return Err(refusal("guest epoch cannot interrupt a held host receiving turn"))}let epoch=self.next_epoch;""",
         """ /// 🎯️ Names an epoch far enough ahead that every turn issued before the reserving crossing stays below it.
 pub fn reserve_guest_epoch(&self)->u64{self.next_epoch.saturating_add(1<<20)}
 /// 🎯️ Gives the next guest crossing exactly this reserved epoch.
 pub fn arm_guest_epoch(&mut self,epoch:u64){self.guest_epoch=Some(epoch)}
 fn issue_guest_epoch(&mut self)->Result<u64,ValueError>{if self.held.is_some(){return Err(refusal("guest epoch cannot interrupt a held host receiving turn"))}let epoch=self.guest_epoch.take().filter(|epoch|*epoch>=self.next_epoch).unwrap_or(self.next_epoch);"""),
    ],
    OPERATION: [
        (""" /// 🔁️ Gives the next command of a long-lived operation its whole currencies back. Answers `false` while a turn or a guest crossing is still out.
 pub fn renew_command_currencies(&self)->Result<bool,ValueError>{""",
         """ /// 🔁️ Offers the guest a whole new stock once less than half of any finite currency is left; `None` while the stock suffices
 /// or a turn or a guest crossing is still out. The epoch it names is the one the admitting crossing receives.
 pub fn offer_succession(&self)->Option<semio_framework_actor::OriginalActorSuccession>{
  let original=self.original.try_lock().ok()?;if original.checkout.is_some(){return None}
  let operation=original.operation.as_ref()?;if operation.closed||operation.cleanup||operation.guest.pending(){return None}
  let(whole,left)=(original.treasury.policy().operation,original.treasury.original_remaining());
  let(semantic,infrastructure)=(operation.request.retained,operation.infrastructure.retained);
  let low=left.maximum_items<whole.maximum_items/2||left.maximum_copy_bytes<whole.maximum_copy_bytes/2||left.maximum_capacity_bytes<whole.maximum_capacity_bytes/2||left.maximum_release_bytes<whole.maximum_release_bytes/2||original.root.below_half()||operation.guest.below_half(semantic,operation.request.work_units,infrastructure,operation.infrastructure.work_fuel);
  if !low{return None}
  let extent=|left:usize,right:usize|left.saturating_add(right).min(u32::MAX as usize);
  let grant=RetainedCloneGrant{maximum_items:extent(semantic.maximum_items,infrastructure.maximum_items),maximum_copy_bytes:extent(semantic.maximum_copy_bytes,infrastructure.maximum_copy_bytes),maximum_capacity_bytes:extent(semantic.maximum_capacity_bytes,infrastructure.maximum_capacity_bytes),maximum_release_bytes:extent(semantic.maximum_release_bytes,infrastructure.maximum_release_bytes),maximum_depth:semantic.maximum_depth.max(infrastructure.maximum_depth)};
  let root=original.root.policy();
  Some(semio_framework_actor::OriginalActorSuccession{operation:root.operation,generation:root.generation,epoch:original.treasury.reserve_guest_epoch(),successor:semio_framework_trace::allocate_operation_id().0,grant,fuel:operation.request.work_units.saturating_add(operation.infrastructure.work_fuel)})
 }
 /// 🎯️ Gives the crossing about to be issued the epoch the offered succession names.
 pub fn arm_succession_epoch(&self,epoch:u64){if let Ok(mut original)=self.original.try_lock(){original.treasury.arm_guest_epoch(epoch)}}
 /// 🤝️ Renews the host treasury and ledger after the guest answered that it adopted the successor, and only then.
 pub fn adopt_succession(&self)->Result<bool,ValueError>{"""),
    ],
    GUEST: [
        (""" /// 🔁️ Forgets what earlier commands spent and released; escrow still held stays counted.
 pub(crate) fn renew(&mut self){for account in &mut self.accounts{account.observed=GuestUsage::default();account.forfeited=GuestUsage::default();}}""",
         """ /// 🔁️ Forgets what earlier commands spent and released; escrow still held stays counted.
 pub(crate) fn renew(&mut self){for account in &mut self.accounts{account.observed=GuestUsage::default();account.forfeited=GuestUsage::default();}self.last=None;}
 /// 🌓️ Whether either purpose has used more than half of any of its currencies.
 pub(crate) fn below_half(&self,semantic:RetainedCloneGrant,semantic_work:u64,infrastructure:RetainedCloneGrant,infrastructure_work:u64)->bool{
  self.accounts.iter().zip([(semantic,semantic_work),(infrastructure,infrastructure_work)]).any(|(account,(whole,work))|account.usage().is_ok_and(|used|used.items>whole.maximum_items/2||used.copy>whole.maximum_copy_bytes/2||used.capacity>whole.maximum_capacity_bytes/2||used.release>whole.maximum_release_bytes/2||used.work>work/2))
 }"""),
    ],
    POLL: [
        ("    pub input_pending: bool,\n", "    pub input_pending: bool,\n    pub succeeding: bool,\n    pub succession_answer: Option<bool>,\n"),
        ("Self { origin_binding:None,", "Self { succeeding:false,succession_answer:None,origin_binding:None,"),
        ("""    pub fn request_core_retirement_step(""",
         """    /// 🔁️ Turns the freshly begun round into a succession: its input is the successor wire and its guest call admits it.
    pub fn begin_succession(&mut self){if self.phase==Phase::Encode{self.succeeding=true;self.succession_answer=None;}}
    pub fn request_core_retirement_step("""),
        ("self.input_budget = None; self.phase = if self.failed { Phase::Fault } else { Phase::Poll }; },",
         "self.input_budget = None; self.phase = if self.failed { Phase::Fault } else if self.succeeding { Phase::Boot } else { Phase::Poll }; },"),
        ("""Phase::ReleaseBoot=>{if result.value.is_some(){return Err(invalid("Poll boot deallocator returned a value"))}""",
         """Phase::ReleaseBoot if self.succeeding=>{if result.value.is_some(){return Err(invalid("Poll boot deallocator returned a value"))}self.succeeding=false;self.succession_answer=Some(matches!(self.close_kind.take(),Some(OriginalActorFixedKind::Admission{ready:true,refusal:None})));self.phase=Phase::CloseDecoder;}
            Phase::ReleaseBoot=>{if result.value.is_some(){return Err(invalid("Poll boot deallocator returned a value"))}"""),
    ],
    SESSION: [
        ("next_result:ManuallyDrop<Option<Result<NextRound,OriginalTurnFailure>>>,input_admitted:bool,",
         "next_result:ManuallyDrop<Option<Result<NextRound,OriginalTurnFailure>>>,input_admitted:bool,offered:Option<DslValue>,offered_epoch:u64,epoch_due:bool,succession_answer:Option<bool>,"),
        ("Self{driver:ManuallyDrop::new(driver),", "Self{offered:None,offered_epoch:0,epoch_due:false,succession_answer:None,driver:ManuallyDrop::new(driver),"),
        (""" /// 🔁️ See [`GuestRelayWakeDriver::renew_command_currencies`].
 pub fn renew_command_currencies(&self)->Result<bool,semio_framework_value::ValueError>{self.driver.renew_command_currencies()}""",
         """ /// 🔁️ Between a delivered command and the next one, offers the guest a new stock when the old one is half used.
 pub fn offer_succession(&mut self)->bool{
  if !self.delivered||self.offered.is_some()||self.stage!=0||self.guest.is_some()||self.next_result.is_some(){return false}
  let Some(succession)=self.driver.offer_succession()else{return false};
  self.offered_epoch=succession.epoch;self.succession_answer=None;self.offered=Some(semio_plugin_guest_contract::actor_input_wire::ActorInputWire::Succeed{succession}.to_value());true
 }
 /// ⏳️ Whether an offered succession still has its round to drive.
 pub fn succession_offered(&self)->bool{self.offered.is_some()}
 /// 🤝️ The guest's answer to the last completed succession round: whether both sides now run on the new stock.
 pub fn succession_answer(&self)->Option<bool>{self.succession_answer}"""),
        ("let producer=self.producer.as_mut().unwrap();let place=&mut self.next_place;let result=&mut*self.next_result;let delivered=&mut self.delivered;let admitted=&mut self.input_admitted;let mut ready=false;",
         "let succeeding=self.offered.is_some();let producer=self.producer.as_mut().unwrap();let place=&mut self.next_place;let result=&mut*self.next_result;let delivered=&mut self.delivered;let admitted=&mut self.input_admitted;let mut ready=false;"),
        ("*result=Some(poll.begin_next_step(cx).map(|ready|next_round(ready,continuation)));",
         "*result=Some(poll.begin_next_step(cx).map(|ready|{if ready&&succeeding&&!continuation{poll.begin_succession();}next_round(ready,continuation)}));"),
        ("self.retain(turn,false);if self.failure.is_some(){GuestPollSessionStatus::Refused}else if ready{GuestPollSessionStatus::Ready}else{GuestPollSessionStatus::Pending}",
         "self.retain(turn,false);if ready&&!self.input_admitted{self.offered=None;}if self.failure.is_some(){GuestPollSessionStatus::Refused}else if ready{GuestPollSessionStatus::Ready}else{GuestPollSessionStatus::Pending}"),
        ("""  let status=self.drive_inner(Some(input),false,receive);
""",
         """  let status=match self.offered.take(){Some(wire)=>{let status=self.drive_inner(Some(&wire),false,receive);if self.succession_answer.is_none(){self.offered=Some(wire)}status},None=>self.drive_inner(Some(input),false,receive)};
"""),
        ("let mut ack_kind=0usize;let mut result=self.driver.dispatch_operation_step(false,cleanup,",
         "let mut ack_kind=0usize;let mut answered=None;let mut epoch_due=false;let mut result=self.driver.dispatch_operation_step(false,cleanup,"),
        ("""   if poll.terminal_is_empty(){
    if !cleanup&&fault_bytes_ready&&poll.failed{""",
         """   if poll.terminal_is_empty(){
    answered=poll.succession_answer.take();
    if !cleanup&&fault_bytes_ready&&poll.failed{"""),
        ("""   if frozen.is_none()&&self.guest.is_none(){let Some(next)=poll.next_guest_subloan_step(cx)? else { return Ok(()) };request=next;}""",
         """   if frozen.is_none()&&self.guest.is_none(){let Some(next)=poll.next_guest_subloan_step(cx)? else { return Ok(()) };epoch_due=next.is_some()&&poll.succeeding&&poll.phase==Phase::Boot;request=next;}"""),
        ("""  if status==Some(GuestPollSessionStatus::Complete)&&fault_bytes_ready&&!cleanup{""",
         """  if epoch_due{self.epoch_due=true;}
  if let Some(adopted)=answered{self.delivered=true;let renewed=adopted&&match self.driver.adopt_succession(){Ok(renewed)=>renewed,Err(error)=>{self.retain(Err(error.into()),cleanup);false}};self.succession_answer=Some(renewed);if adopted&&!renewed{self.retain(Err(ValueError::new(ValueRefusalKind::InvariantViolated,"guest adopted a successor the host treasury could not renew").into()),cleanup);}}
  if status==Some(GuestPollSessionStatus::Complete)&&fault_bytes_ready&&!cleanup{"""),
        ("""   2=>{let request=self.request.unwrap();let producer=self.producer.as_mut().unwrap();""",
         """   2=>{let request=self.request.unwrap();if self.epoch_due{self.driver.arm_succession_epoch(self.offered_epoch);}let producer=self.producer.as_mut().unwrap();"""),
        ("Ok(Some(loan))=>{self.guest=Some(loan);self.stage=3},", "Ok(Some(loan))=>{self.epoch_due=false;self.guest=Some(loan);self.stage=3},"),
    ],
    NATIVE: [
        ("""        next_poll_phase(poll, scope, deadline, NativePoll::next_input_step)?;
        let admitted = poll.input_admitted();
""",
         """        next_poll_phase(poll, scope, deadline, NativePoll::next_input_step)?;
        if poll.succession_offered() {
            let source = EventJsonSource(&[]);
            let input = poll.event_input(&source, None).map_err(|error| PluginArtifactChannel::not_wired("guest poll input", error))?;
            let input = std::pin::pin!(input);
            loop {
                scope.checkpoint()?;
                let status = poll.drive_step(input.as_ref(), &mut |_, _, _| Ok(true));
                scope.observe_command_execution(poll.execution_fuel_spent())?;
                match status {
                    GuestPollSessionStatus::Complete => break,
                    GuestPollSessionStatus::Pending | GuestPollSessionStatus::Delivered if std::time::Instant::now() < deadline => {}
                    GuestPollSessionStatus::Pending | GuestPollSessionStatus::Delivered => return Err(poll_deadline_fault(poll)),
                    _ => return Err(poll_fault(poll, status)),
                }
            }
            if std::env::var_os("SEMIO_ESCROW_TRACE").is_some() { eprintln!("[semio-os-mcp] succession renewed={:?} spent={:?} (items, copy bytes, release bytes)", poll.succession_answer(), poll.spent_currencies()); }
            continue;
        }
        let admitted = poll.input_admitted();
"""),
    ],
    TURNS: [
        ("""            if let Some(guest) = self.instances.get(&instance) {
                if std::env::var_os("SEMIO_ESCROW_TRACE").is_some() {
                    eprintln!("[semio-os-mcp] command spent={:?} (items, copy bytes, release bytes)", guest.spent_currencies());
                }
""",
         """            if let Some(guest) = self.instances.get_mut(&instance) {
                if std::env::var_os("SEMIO_ESCROW_TRACE").is_some() {
                    eprintln!("[semio-os-mcp] command spent={:?} (items, copy bytes, release bytes)", guest.spent_currencies());
                }
                let offered = guest.offer_succession();
                if std::env::var_os("SEMIO_ESCROW_TRACE").is_some() && offered {
                    eprintln!("[semio-os-mcp] succession offered instance={instance} spent={:?}", guest.spent_currencies());
                }
"""),
    ],
}

def version():
    """v2 adds the root renewal to v1."""
    if "root.renew(" not in open(os.path.join(BASE, OPERATION), encoding="utf-8").read():
        return "v1" if "pub fn offer_succession" in open(os.path.join(BASE, OPERATION), encoding="utf-8").read() else "none"
    if "tracing:bool,traced:String," in open(os.path.join(BASE, SESSION), encoding="utf-8").read():
        return "v4"
    present = [new in open(os.path.join(BASE, path), encoding="utf-8").read() for path, edits in EDITS.items() for _, new in edits]
    return "v3" if all(present) else "v2" if "self.budget=None;self.phase=Phase::Complete;}" in open(os.path.join(BASE, POLL), encoding="utf-8").read() else "mixed"

if sys.argv[2:]:
    print("version", version(), sys.argv[1])
    sys.exit(0)
# v3: the round ends through CloseDecoder, because a decoder that never ran is not terminal-empty until it is closed
V2_END = "self.budget=None;self.phase=Phase::Complete;}\n            Phase::ReleaseBoot=>"
V3_END = "self.phase=Phase::CloseDecoder;}\n            Phase::ReleaseBoot=>"
# v4: the offered wire keeps one address across steps, and a succession round is traced under SEMIO_ESCROW_TRACE
TRACE = [
    (SESSION, "input_admitted:bool,offered:Option<DslValue>,", "input_admitted:bool,tracing:bool,traced:String,offered:Option<Box<DslValue>>,"),
    (SESSION, "Self{offered:None,", "Self{tracing:false,traced:String::new(),offered:None,"),
    (SESSION, "self.offered=Some(semio_plugin_guest_contract::actor_input_wire::ActorInputWire::Succeed{succession}.to_value());true", "self.tracing=std::env::var_os(\"SEMIO_ESCROW_TRACE\").is_some();self.traced.clear();self.offered=Some(Box::new(semio_plugin_guest_contract::actor_input_wire::ActorInputWire::Succeed{succession}.to_value()));true"),
    (SESSION, "let status=self.drive_inner(Some(&wire),false,receive);if self.succession_answer.is_none(){self.offered=Some(wire)}status", "let status=self.drive_inner(Some(&*wire),false,receive);if self.succession_answer.is_none(){self.offered=Some(wire)}if self.tracing{let line=format!(\"drive stage={} status={status:?} request={:?} loan={} failure={}\",self.stage,self.request.map(|request|(request.purpose,request.header_bytes)),self.guest.is_some(),self.failure.is_some());if line!=self.traced{eprintln!(\"[succession] {line}\");self.traced=line;}}if self.succession_answer.is_some(){self.tracing=false;}status"),
    (SESSION, "let mut answered=None;let mut epoch_due=false;", "let mut answered=None;let mut epoch_due=false;let tracing=self.tracing;let stage=self.stage;let mut seen=String::new();"),
    (SESSION, "   if profiling {ack_kind=", "   if tracing{seen=format!(\"ack stage={stage} phase={:?} succeeding={} answer={:?} fixed={:?} scalar_started={} frozen={} input_progress={} outcome={} budget={} input_budget={} unit_empty={} decoder_empty={} terminal={}\",poll.phase,poll.succeeding,poll.succession_answer,poll.fixed_receipt().map(|call|call.kind),poll.scalar_started,poll.frozen,poll.input_progress_pending(),poll.outcome.is_some(),poll.budget.is_some(),poll.input_budget.is_some(),poll.unit.terminal_is_empty(),poll.decoder.terminal_is_empty(),poll.terminal_is_empty());}\n   if profiling {ack_kind="),
    (SESSION, "  if epoch_due{self.epoch_due=true;}", "  if tracing&&!seen.is_empty()&&seen!=self.traced{eprintln!(\"[succession] {seen}\");self.traced=seen;}\n  if epoch_due{self.epoch_due=true;}"),
    (POLL, "self.fixed=Some(call);self.journal_identity=Some(view.identity());", "if self.succeeding&&std::env::var_os(\"SEMIO_ESCROW_TRACE\").is_some(){eprintln!(\"[succession] guest answered phase={:?} {:?}\",self.phase,call.kind);}self.fixed=Some(call);self.journal_identity=Some(view.identity());"),
]
planned = {}
for path, edits in EDITS.items():
    full = os.path.join(BASE, path)
    text = open(full, encoding="utf-8").read()
    if path == POLL:
        text = text.replace(V2_END, V3_END)
    if path == OPERATION and "pub fn offer_succession" in text and "original.root.below_half()" not in text:
        text = text.replace("||operation.guest.below_half(", "||original.root.below_half()||operation.guest.below_half(")
    if path == TURNS:
        text = text.replace("""                guest.renew_command_currencies().map_err(|error| Self::not_wired("command currencies", format!("{error:?}")))?;\n""", "")
    for old, new in edits:
        if new in text or path == OPERATION and "pub fn offer_succession" in text or path == SESSION and "tracing:bool,traced:String," in text:
            continue
        if text.count(old) != 1:
            sys.exit(f"anchor {text.count(old)}x in {path}: {old[:100]!r}")
        text = text.replace(old, new)
    if path == OPERATION:
        text = text.replace("  treasury.renew()?;operation.guest.renew();Ok(true)", "  root.renew(semio_framework_trace::allocate_operation_id().0)?;treasury.renew()?;operation.guest.renew();Ok(true)")
        adopt = text.index("pub fn adopt_succession")
        text = text[:adopt] + text[adopt:].replace("let super::WakeDriverState{treasury,operation,..}=&mut *original;", "let super::WakeDriverState{treasury,operation,root,..}=&mut *original;", 1)
    planned[full] = text
for path, old, new in TRACE:
    full = os.path.join(BASE, path)
    text = planned[full]
    if new not in text:
        if text.count(old) != 1:
            sys.exit(f"trace anchor {text.count(old)}x in {path}: {old[:100]!r}")
        planned[full] = text.replace(old, new)
for full, text in planned.items():
    if open(full, encoding="utf-8").read() != text:
        open(full, "w", encoding="utf-8").write(text)
        print("changed", os.path.relpath(full, BASE))
print("ok", sys.argv[1])
