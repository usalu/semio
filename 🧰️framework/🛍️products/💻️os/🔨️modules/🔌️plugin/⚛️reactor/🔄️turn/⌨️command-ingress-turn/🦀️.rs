//! ⌨️ Command ingress phase of the reactor turn: the retained ingress owner, its cancellation by instance close, its resumption and the admission of one inbound command page. See [`super`].

use super::*;
use semio_plugin_reactor_lifecycle::command_stall::{command_stalled, note_command_turn, CommandTurnLedger, COMMAND_STALLED_FAULT_CODE};
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime;
use semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority;
use semio_framework::kernel::{CommandIngressStatus, CommandPageCursor, CommandPageSet, FixedCommandPage};

/// 🍽️ The consecutive turns a retained generic command stays unapplied before the live cleanup repeats its step inside every turn: what the command waits for may only be freed by maintenance, and a maintenance step is a whole job session of about 46 turns.
const COMMAND_MAINTENANCE_WAIT_TURNS:u32=8;
const COMMAND_COMMIT_WITNESS_NEGOTIATED:bool=false;
const COMMAND_WINDOW_SELECTION_NEGOTIATED:bool=false;
const COMMAND_PICKER_CUSTODY_NEGOTIATED:bool=false;

/// 🧮️ Each generic action demand is admitted only by its independent negotiated lane.
fn generic_command_demands(kind:u8,metadata:u32,witness:bool,selection:bool,picker:bool)->Option<(bool,bool,bool)>{if kind==28||metadata&!7!=0||(metadata!=0&&kind!=1)||(metadata&1!=0&&!witness)||(metadata&2!=0&&!selection)||(metadata&4!=0&&!picker){None}else{Some((metadata&1!=0,metadata&2!=0,metadata&4!=0))}} 


/// 🧾️ Validates generic command metadata without treating presence metadata as a witness.
fn generic_command_commit_witness(kind:u8,metadata:u32,negotiated:bool)->Option<bool>{match (kind,metadata,negotiated){(28,_,_)=>None,(_,0,_)=>Some(false),(1,1,true)=>Some(true),_=>None}}

thread_local!{
    static COMMAND_PENDING_TURNS:std::cell::Cell<(u32,u64,u32)>=const{std::cell::Cell::new((0,0,0))};
}

/// 📏️ Counts one more turn of the retained generic command `seq` of `instance` that ends unapplied; another command restarts the count.
fn note_pending_command_turn(instance:u32,seq:u64){COMMAND_PENDING_TURNS.with(|slot|{let (i,s,n)=slot.get();slot.set((instance,seq,if (i,s)==(instance,seq){n.saturating_add(1)}else{1}))})}

/// 🏁️ Ends the count of the retained generic command that completed.
fn end_pending_command_turns(){COMMAND_PENDING_TURNS.with(|slot|slot.set((0,0,0)))}

/// 🍽️ Whether the retained generic command has waited for [`COMMAND_MAINTENANCE_WAIT_TURNS`] consecutive turns, so this turn's live cleanup repeats its step while each step still moves retained stock.
pub(super) fn retained_command_waits_for_maintenance()->bool{COMMAND_PENDING_TURNS.with(|slot|slot.get().2>=COMMAND_MAINTENANCE_WAIT_TURNS)}

/// ⌨️ The command ingress status, retained owner and exact lifetime one turn carries between its ingress steps.
pub(super) struct CommandIngressTurn<'a> {
    status: CommandIngressStatus,
    state: std::pin::Pin<&'a ReactorTurnState>,
    loan: CommandIngressLoan<'a>,
    close_instances: Vec<u32>,
}

/// 🧾️ Whether a command page violates the fixed page, command or presence limits, its instance is not live or its instance is closing.
fn command_page_invalid<PA: PluginApp>(runtime: &PluginRuntime<PA>, cursor: &CommandPageCursor, page: &FixedCommandPage, close_instances: &[u32]) -> bool {
    !runtime.guest_lifetimes.borrow().get(cursor.instance).is_some_and(|slot| slot.cell.is_live())
        || close_instances.contains(&cursor.instance)
        || page.len() > semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES
        || cursor.page_count == 0
        || cursor.page_count as usize > semio_framework::kernel::command_maximum_pages(cursor.kind)
        || cursor.command_count == 0
        || cursor.command_count as usize > semio_framework::kernel::COMMAND_BATCH_MAXIMUM_ITEMS
        || cursor.command_index >= cursor.command_count
        || cursor.page_index >= cursor.page_count
        || cursor.item_count as usize > semio_framework::kernel::COMMAND_BATCH_MAXIMUM_ITEMS
        || (cursor.kind == 28 && cursor.page_count != cursor.item_count.max(1))
        || (cursor.kind == 28 && ((cursor.item_count == 0) != page.is_empty()))
        || (cursor.kind != 28
            && (page.is_empty()
                || cursor.item_count != 0
                || generic_command_demands(cursor.kind,cursor.metadata,COMMAND_COMMIT_WITNESS_NEGOTIATED,COMMAND_WINDOW_SELECTION_NEGOTIATED,COMMAND_PICKER_CUSTODY_NEGOTIATED).is_none()
                || (cursor.page_index == 0 && cursor.kind != page.as_slice()[0])
                || (cursor.page_index.checked_add(1).is_some_and(|next| next < cursor.page_count) && page.len() != semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES)))
}

/// ⌨️ Runs the whole command ingress step of one turn and returns the status the turn reports.
///
/// 📥️ A page that names a different command on THIS instance is the host saying it has
/// moved on: it drives one command per instance at a time, so the owner retained here can
/// no longer have a driver. It is superseded into the retiring lane (see
/// `COMMAND_INGRESS_RETIRING_SLOT`) and the host is asked for this page once more, which
/// the now-free live lane admits on the next turn. A page for ANOTHER instance is genuine
/// backpressure — that owner's host driver is still live — and waits as it always did.
///
/// 📥️ Taken only when it IS the assembly this page belongs to. An `if let` on a bare
/// `retained.take()` dropped every other owner shape on the floor — the page went with it,
/// the turn still answered `Idle`, and the host's drain then spun its whole continuation
/// ceiling asking a reactor that no longer owned anything.
///
/// 📥️ The terminal arm this chain never had: a page that matches no admission shape is a
/// page nobody owns, and it says so by name instead of leaving the turn `Idle` with the
/// page silently gone.
pub(super) async fn drive_command_ingress<PA: PluginApp>(runtime: &PluginRuntime<PA>, state:std::pin::Pin<&ReactorTurnState>, command_page: &mut Option<(CommandPageCursor, FixedCommandPage)>, close_instances: Vec<u32>, effects: &mut Vec<Effect>, identity: &mut EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<CommandIngressStatus, semio_framework_job::OriginalTurnFailure> {
    close_instance_command_origin(runtime,cx)?;
    let mut turn=CommandIngressTurn{status:CommandIngressStatus::Idle,state,loan:state.checkout(COMMAND_INGRESS_LIVE_SLOT)?,close_instances};
    let resumed=turn.resume(runtime,command_page.is_some(),cx)?;
    if !resumed{let status=command_page.as_ref().map_or(CommandIngressStatus::Idle,|(cursor,_)|CommandIngressStatus::Backpressure(cursor.clone()));return Ok(match command_ingress_while_owned(status,turn.loan.lane.slot.peek().and_then(|entry|entry.state.as_ref()).map(command_ingress_owner_cursor)){CommandIngressStatus::CommandPending(cursor) if cx.retained_grant().maximum_items==0&&command_stalled(note_command_turn(cursor.instance,cursor.seq,true))=>CommandIngressStatus::Fault{cursor,fault:COMMAND_STALLED_FAULT_CODE.as_bytes().to_vec()},status=>status})}
    turn.cancel_for_close(cx)?;
    turn.readmit_pending_presence(runtime);
    turn.exchange_presence(runtime, effects, identity, cx).await?;
    turn.exchange_generic(runtime, effects, identity, cx).await?;
    if let Some((cursor,page)) = command_page.as_ref() {
        if command_page_invalid(runtime,cursor,page,&turn.close_instances){turn.status=CommandIngressStatus::Fault{cursor:cursor.clone(),fault:b"plugin.command-page-invalid".to_vec()};return turn.finish(cx)}
        let key = native_close_key(runtime, cursor.instance)?;
        let admitted = {
            let mut lifetimes = runtime.guest_lifetimes.try_borrow_mut().map_err(|_| reactor_close_fault("command Source lifetime is busy"))?;
            let slot = lifetimes.get_mut(cursor.instance).ok_or_else(|| reactor_close_fault("command Source lifetime is missing"))?;
            slot.admit_command_origin(key, cx)?
        };
        if !admitted{turn.status=CommandIngressStatus::Backpressure(cursor.clone());return turn.finish(cx)}
        turn.admit_page(runtime,command_page, effects, identity, cx).await?;
    }
    turn.finish(cx)
}

fn close_instance_command_origin<PA:PluginApp>(runtime:&PluginRuntime<PA>,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
 use semio_plugin_reactor_lifecycle::instance_lifetime::Phase;
 let mut lifetimes=runtime.guest_lifetimes.try_borrow_mut().map_err(|_|reactor_close_fault("command origin close lifetime is busy"))?;
 for index in 0..lifetimes.slots.values.len(){let Some(slot)=lifetimes.slots.get_mut(index)else{continue};if !matches!(slot.cell.phase,Phase::Closing|Phase::Retired)||slot.command_origin.terminal_is_empty(){continue}slot.close_command_origin(&ReactorClosePeers,cx)?;break}Ok(())
}

/// 🪜️ Repeats one paid retirement step within the turn's own slice while each step makes physical progress, so a retained owner with many frames retires in a few turns instead of one step per turn; stops on completion, on the slice ending or on a step that spent nothing.
fn step_until_slice(cx:&mut semio_framework_job::StepContext<'_>,mut step:impl FnMut(&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
    loop{
        let before=cx.retained_progress();
        if step(cx)?{return Ok(true)}
        if cx.should_yield()||cx.retained_progress()==before{return Ok(false)}
    }
}

/// 🔒️ Recognizes only the borrowed, unspent revision precondition after its command source is retired.
fn settled_document_revision_refusal(failure: &semio_framework_job::OriginalTurnFailure) -> bool {
    failure.effects == Default::default()
        && failure.receipt_refusal.is_none()
        && failure.context_refusal.is_none()
        && failure.work_refusal.is_none()
        && failure.primary_value().is_some_and(|cause| {
            cause.kind == semio_framework_value::ValueRefusalKind::InvalidValue
                && matches!(&cause.message, std::borrow::Cow::Borrowed("staging.document-revision"))
        })
}

/// 🧯️ The ingress bytes of a failure that refuses only its own command once that command's owners are retired: the revision conflict or a contained fault ({@link semio_framework_job::contained_fault}). Every other failure fails the turn.
fn scoped_command_refusal(failure:&semio_framework_job::OriginalTurnFailure)->Option<Vec<u8>>{
    if settled_document_revision_refusal(failure){return Some(b"staging.document-revision".to_vec())}
    semio_framework_job::contained_fault(failure).map(|fault|semio_framework_diagnostic::encode_fault_bytes(&fault))
}

fn presence_readmission_allowed(status:&CommandIngressStatus)->bool{matches!(status,CommandIngressStatus::Idle)}

fn resume_lane(state:std::pin::Pin<&ReactorTurnState>,loan:&mut CommandIngressLoan<'_>,allow_empty:bool,cx:&mut semio_framework_job::StepContext<'_>,validate:impl FnOnce(instance_lifetime::NativeCloseKey,&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
    step_retiring_command_ingress(state,allow_empty,cx)?;
    let ready=if loan.lane.slot.return_is_pending(){step_until_slice(cx,|cx|loan.lane.slot.settle_step(cx))?}else{true};
    if !ready{return Ok(false)}
    if !allow_empty&&loan.lane.slot.peek().is_none(){return Ok(false)}
    if let Some(key)=loan.lane.slot.peek().map(|entry|entry.key){validate(key,cx)?;}
    loan.lend(cx)
}

impl CommandIngressTurn<'_> {
    const FAILED_SOURCE_DRAIN_UNITS_PER_TURN:usize=16;

    /// 🔁️ Takes the retained owner of the live slot and marks its instance for cancellation when its lifetime is no longer the exact retained one.
    fn resume<PA:PluginApp>(&mut self,runtime:&PluginRuntime<PA>,allow_empty:bool,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let lent=resume_lane(self.state,&mut self.loan,allow_empty,cx,|key,cx|runtime.guest_lifetimes.try_borrow().map_err(|_|reactor_close_fault("command Source lifetime is busy"))?.get(key.instance()).ok_or_else(||reactor_close_fault("retained command Source lifetime is missing"))?.command_origin.validate(cx))?;
        if !lent{return Ok(false)}
        if let Some(key)=self.loan.key(){if native_close_key(runtime,key.instance()).ok()!=Some(key){self.close_instances.push(key.instance());}}
        Ok(true)
    }

    /// 🚫️ Cancels the retained owner of every instance closing this turn and steps an owner that is already closing.
    fn cancel_for_close(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
        let Some(owner)=self.loan.state()else{return Ok(())};let cursor=command_ingress_owner_cursor(owner);
        if self.close_instances.contains(&cursor.instance)||matches!(owner,CommandIngressOwner::Presence{closing:true,..}|CommandIngressOwner::ClosingAssembly{..}|CommandIngressOwner::ClosingPresencePage{..}|CommandIngressOwner::ClosingPresenceFault{..}){
            self.status=semio_framework::kernel::CommandIngressStatus::CommandPending(cursor.clone());
            if let Some(slot)=self.loan.state_slot(){retire_command_ingress(slot,cx)?;if slot.is_none(){self.status=semio_framework::kernel::CommandIngressStatus::Fault{cursor,fault:b"plugin.command-cancelled-by-close".to_vec()};}}
        }Ok(())
    }

    /// 🎟️ Offers the exact pending presence page to its published instance owner again.
    fn readmit_pending_presence<PA: PluginApp>(&mut self, runtime: &PluginRuntime<PA>) {
        if !presence_readmission_allowed(&self.status){return}
        let Some(CommandIngressOwner::Presence{cursor:active,publication_generation,pending_page,..})=self.loan.state_mut() else { return };
        let Some((cursor,page))=pending_page.take() else { return };
        match semio_plugin_runtime_ops::ops_typed_operations::plugin_push_reserved_presence_page(runtime, cursor.instance, *publication_generation, cursor.page_index, page) {
            Ok(()) => {
                self.status = CommandIngressStatus::PageAccepted(cursor.clone());
                *active=cursor;
            }
            Err((_fault, page)) => {
                self.status = CommandIngressStatus::CommandPending(cursor.clone());
                *pending_page=Some((cursor,page));
            }
        }
    }

    /// 👥️ Exchanges one presence page of the retained presence owner when the turn has no other status.
    async fn exchange_presence<PA:PluginApp>(&mut self,runtime:&PluginRuntime<PA>,effects:&mut Vec<Effect>,identity:&mut EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
        if !matches!(self.status,CommandIngressStatus::Idle){return Ok(())}let Some(CommandIngressOwner::Presence{cursor,exchange,exchange_close,construction,terminal,terminal_fault,..})=self.loan.state_mut()else{return Ok(())};let cursor=cursor.clone();
        if !close_exchange_owner(exchange,exchange_close,cx)?{return Ok(())}
        if *terminal{let fault=terminal_fault.take();self.status=terminal_command_ingress(cursor,fault);self.loan.put_state(None);return Ok(())}
        if !semio_framework_job::admit_original_construction_settled(cx,construction,exchange,semio_framework_job::OriginalConstructionDemand{items:1,copy_bytes:std::mem::size_of_val(exchange),capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|semio_framework_value::RetainedWorkOutcome{result:Ok((semio_plugin_runtime_ops::ops_ingress::OriginalCommandExchangeState::empty(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<semio_plugin_runtime_ops::ops_ingress::OriginalCommandExchangeState>>(),..Default::default()})),work:1})?{return Ok(())}
        let mut output=plugin_exchange_turn(runtime,cursor.instance,&mut None,exchange.as_mut().expect("presence retains its Source output state"),identity,cx).await?;
        if output.presence_terminal==Some(cursor.seq){*terminal=true;*terminal_fault=output.presence_terminal_fault.take();}
        route_exchange_output(cursor.instance,output,effects,cx)
    }

    /// 🧹️ Drains the instance-owned sources of a failed command (typed command, tool tags, reservations, action parser, command lease) under the failed command's own grant, so the next command never waits for the background maintenance pump to return them; `true` once the original caller owns none.
    fn drain_failed_command_sources<PA:PluginApp>(runtime:&PluginRuntime<PA>,instance:u32,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let Some(cell)=runtime.instances.try_borrow().ok().and_then(|instances|instances.get(instance).cloned())else{return Ok(true)};
        for _ in 0..Self::FAILED_SOURCE_DRAIN_UNITS_PER_TURN{
            if cx.should_yield(){return Ok(false)}
            match semio_plugin_reactor_lifecycle::life_cleanup_pumps::runtime_drain_maintenance_source(&cell,cx)?{
                semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Complete(_)=>return Ok(true),
                semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(receipt) if receipt!=Default::default()=>{}
                _=>return Ok(false),
            }
        }
        Ok(false)
    }

    /// 🔁️ Retries the retained generic command with the instance that owns it.
    async fn exchange_generic<PA:PluginApp>(&mut self,runtime:&PluginRuntime<PA>,effects:&mut Vec<Effect>,identity:&mut EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
        if self.loan.state().is_none_or(|owner|!owner.exchange_may_run(&self.close_instances)){return Ok(())}
        let Some(CommandIngressOwner::Generic{cursor,command,exchange,exchange_close,output,..})=self.loan.state_mut()else{return Ok(())};let cursor=cursor.clone();note_pending_command_turn(cursor.instance,cursor.seq);
        self.status=match advance_command_cursor(cursor.clone()){Ok(terminal)=>CommandIngressStatus::CommandPending(terminal),Err(cursor)=>CommandIngressStatus::Fault{cursor,fault:b"plugin.command-page-index-exhausted".to_vec()}};
        if matches!(command.as_ref(), Some((_, semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::FailedDecoded { .. }))) {
            if !Self::drain_failed_command_sources(runtime,cursor.instance,cx)?{return Ok(())}
            let retired = retire_command_ingress(self.loan.state_slot().expect("failed command retains its original ingress lane"), cx);
            if let Err(failure) = retired {
                if let Some(fault) = scoped_command_refusal(&failure).filter(|_| self.loan.state().is_none()) {
                    end_pending_command_turns();
                    self.status = terminal_command_ingress(cursor, Some(fault));
                    return Ok(());
                }
                return Err(failure);
            }
            return Ok(());
        }
        if output.is_none(){let state=exchange.as_mut().expect("retained Source exchange state precedes command execution");if !state.admit_mounted_origin(&cursor,cx)?{return Ok(())}let mut ledger=CommandTurnLedger::new();loop{let before=(cx.fuel_remaining(),cx.retained_progress());semio_framework_job::StepLedger::clear_silent_gate();match plugin_exchange_turn(runtime,cursor.instance,command,state,identity,cx).await{
            Ok(produced)=>{if state.applied{let mut produced=produced;if let Err(refusal)=collect_original_publication_receipts(&mut produced,cx){return Err(retain_refused_publication(cursor.instance,produced,refusal,cx))}*output=Some(produced);break}else{
                let after=cx.retained_progress();let cost=[before.0.saturating_sub(cx.fuel_remaining()),after.copied_items.saturating_sub(before.1.copied_items)as u64,after.copied_bytes.saturating_sub(before.1.copied_bytes)as u64,after.retained_capacity_bytes.saturating_sub(before.1.retained_capacity_bytes)as u64,after.released_bytes.saturating_sub(before.1.released_bytes)as u64];
                let paid=ledger.step(produced.frames.is_empty()&&produced.effects.is_empty()&&produced.events.is_empty(),cost);
                let host_bound=effects.len();
                let routed=route_exchange_output(cursor.instance,produced,effects,cx);
                if routed.is_ok()&&paid&&!matches!(command.as_ref(),Some((_,semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::FailedDecoded{..})))&&quiet_slice_open(effects.len()!=host_bound,cx.should_yield(),guest_turn_executing_us()){continue}
                let (quiet,streak)=std::mem::replace(&mut ledger,CommandTurnLedger::new()).settle(cursor.instance,cursor.seq);
                if quiet&&streak>=64&&streak.is_power_of_two(){semio_plugin_reactor_app::debug_runtime_line(format_args!("[TRACE] command silent turns={streak} instance={} seq={} {}",cursor.instance,cursor.seq,semio_framework_job::StepLedger::silent_gate_text()))}
                if command_stalled(streak)&&matches!(command.as_ref(),Some((_,semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::Decoded(_)))){
                    let fault=semio_framework::Fault::new(semio_framework::FaultOrigin::Framework,semio_framework::FaultCode::new(COMMAND_STALLED_FAULT_CODE),format!("{COMMAND_STALLED_FAULT_CODE}: command {} of instance {} stayed pending for {streak} turns without consuming work or moving retained stock",cursor.seq,cursor.instance));
                    note_command_turn(cursor.instance,cursor.seq,false);
                    semio_plugin_runtime_exchange::exch_plugin_exchange::retain_decoded_exchange_failure(command,Some(fault.into()),(cx.operation(),cx.generation()),None);
                }
                return routed
            }},
            Err(failure)=>{
                if matches!(command.as_ref(),Some((_,semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::Decoded(_)))){semio_plugin_runtime_exchange::exch_plugin_exchange::retain_decoded_exchange_failure(command,Some(failure),(cx.operation(),cx.generation()),None);return Ok(())}return Err(failure)}
        }}}
        if !step_until_slice(cx,|cx|close_exchange_owner(exchange,exchange_close,cx))?{return Ok(())}
        if let Some((_,semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::Decoded(owner)))=command.as_mut(){if !step_until_slice(cx,|cx|cx.with_original_retirement(|cx|owner.close_original_success_step(cx)))?{return Ok(())}}
        if command.is_some(){
            let demand=match command.as_ref(){Some((_,semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::Decoded(owner)))=>owner.archive_handoff_demand(),_=>None};
            let bytes=std::mem::size_of_val(command);let extra=demand.unwrap_or_default();let progress=semio_framework_value::RetainedCloneProgress{copied_items:1+usize::from(demand.is_some()),copied_bytes:bytes.saturating_add(extra.copy_bytes),retained_capacity_bytes:extra.capacity_bytes,released_bytes:extra.release_bytes};
            if cx.retirement_should_yield()||cx.fuel_remaining()<progress.copied_items as u64||cx.retained_grant().maximum_depth<extra.depth.max(1)||!progress.fits(cx.retained_grant()){return Ok(())}cx.retained_progress().checked_add(progress)?;
            if let Some((_,semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::Decoded(owner)))=command.as_mut(){if !cx.with_original_retirement(|cx|owner.publish_archive_abandon(cx))?{return Ok(())}}
            command.take();cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);
        }
        end_pending_command_turns();let mut produced=output.take().expect("actual semantic output survives controlled input retirement");self.status=terminal_command_ingress(cursor.clone(),produced.command_terminal_fault.take());self.loan.put_state(None);route_exchange_output(cursor.instance,produced,effects,cx)
    }

    /// 📄️ Admits one inbound command page against the retained owner: invalid, superseded, presence, first generic page or assembly continuation.
    async fn admit_page<PA: PluginApp>(&mut self, runtime: &PluginRuntime<PA>, incoming: &mut Option<(CommandPageCursor, FixedCommandPage)>, effects: &mut Vec<Effect>, identity: &mut EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        let Some((cursor,page))=incoming.as_ref()else{return Ok(())};let cursor=cursor.clone();
        if self.loan.state().is_none(){let key=native_close_key(runtime,cursor.instance)?;if !self.loan.admit_entry(key,cx)?{self.status=CommandIngressStatus::Backpressure(cursor);return Ok(())}}
        if command_page_invalid(runtime, &cursor, &page, &self.close_instances) {
            self.status = semio_framework::kernel::CommandIngressStatus::Fault { cursor, fault: b"plugin.command-page-invalid".to_vec() };
        } else if self.loan.state().is_some_and(|owner| !same_command_cursor(&command_ingress_owner_cursor(owner), &cursor)) {
            if self.loan.state().is_some_and(|owner| command_ingress_owner_cursor(owner).instance == cursor.instance) && retiring_command_ingress_is_free(self.state) {
                let key=self.loan.key().expect("a retained owner holds its exact lifetime");park_retiring_command_ingress(self.state,key,self.loan.state_slot().expect("the superseded owner retains its Source home"),cx)?;
            }
            self.status = semio_framework::kernel::CommandIngressStatus::Backpressure(cursor);
        } else if matches!(self.loan.state(), Some(CommandIngressOwner::Presence { pending_page:Some(_), .. })) {
            self.status = semio_framework::kernel::CommandIngressStatus::CommandPending(cursor);
        } else if cursor.kind == 28 {
            self.admit_presence_page(runtime, incoming, semio_plugin_actor_host::now_ms()).await;
        } else if cursor.page_index == 0 && self.loan.state().is_none() {
            self.admit_first_generic_page(runtime,incoming, effects, identity, cx).await?;
        } else if let Some(CommandIngressOwner::GenericAssembly { cursor: active, pages }) = {
            match self.loan.state() {
                Some(CommandIngressOwner::GenericAssembly { .. }) => self.loan.take_state(),
                _ => None,
            }
        } {
            self.continue_generic_assembly(runtime,incoming, (active, pages), effects, identity, cx).await?;
        } else {
            self.status = semio_framework::kernel::CommandIngressStatus::Fault { cursor, fault: b"plugin.command-page-unowned".to_vec() };
        }
        Ok(())
    }

    /// 👥️ Admits one presence ingress page: the first reserves the instance's presence admission, later pages push into the published generation.
    async fn admit_presence_page<PA: PluginApp>(&mut self, runtime: &PluginRuntime<PA>, incoming: &mut Option<(CommandPageCursor, FixedCommandPage)>, clock: impl std::future::Future<Output = i64>) {
        let cursor = incoming.as_ref().expect("validated presence input remains caller owned").0.clone();
        if cursor.metadata & !0x1ff != 0 {
            self.status = CommandIngressStatus::Fault { cursor, fault: b"plugin.command-presence-metadata".to_vec() };
            return;
        }
        if cursor.page_index == 0 && self.loan.state().is_none() {
            let now_ms = clock.await;
            match semio_plugin_runtime_ops::ops_typed_operations::plugin_admit_presence_page(runtime, incoming, now_ms) {
                Ok(publication_generation) => {
                    self.loan.put_state(Some(CommandIngressOwner::Presence { cursor: cursor.clone(), publication_generation, pending_page:None, exchange: None, exchange_close: None, construction: Default::default(), construction_failure:None, construction_failure_close:None, closing:false, terminal: false, terminal_fault: None }));
                    self.status = CommandIngressStatus::PageAccepted(cursor);
                }
                Err(_) => self.status = CommandIngressStatus::Backpressure(cursor),
            }
        } else if let Some(CommandIngressOwner::Presence { publication_generation, .. }) = self.loan.state() {
            let publication_generation = *publication_generation;
            let (_, page) = incoming.take().expect("validated presence input remains caller owned");
            match semio_plugin_runtime_ops::ops_typed_operations::plugin_push_reserved_presence_page(runtime, cursor.instance, publication_generation, cursor.page_index, page) {
                Ok(()) => {
                    if let Some(CommandIngressOwner::Presence { cursor: active, .. }) = self.loan.state_mut() {
                        active.page_index = cursor.page_index;
                    }
                    self.status = CommandIngressStatus::PageAccepted(cursor);
                }
                Err((_fault, page)) => {
                    let Some(CommandIngressOwner::Presence{pending_page,..})=self.loan.state_mut()else{unreachable!("presence owner remains resident")};
                    *pending_page=Some((cursor.clone(),page));
                    self.status = CommandIngressStatus::CommandPending(cursor);
                }
            }
        }
    }

    /// 🧱️ Admits the first page of a generic command and exchanges it when it is the only page.
    async fn admit_first_generic_page<PA:PluginApp>(&mut self,runtime:&PluginRuntime<PA>,incoming:&mut Option<(CommandPageCursor,FixedCommandPage)>,effects:&mut Vec<Effect>,identity:&mut EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
        let Some((cursor,_))=incoming.as_ref()else{return Ok(())};let cursor=cursor.clone();
        if cx.should_yield()||cx.fuel_remaining()==0{self.status=CommandIngressStatus::Backpressure(cursor);return Ok(())}
        let mut pages=None;let turn=CommandPageSet::admit_source_step(&mut pages,cursor.page_count as usize,cx.retained_grant());
        self.loan.put_state(pages.map(|pages|CommandIngressOwner::GenericAssembly{cursor:cursor.clone(),pages}));
        let progress=match &turn.result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));cx.consume_retained(progress)?;turn.result?;
        let Some(CommandIngressOwner::GenericAssembly{cursor:active,pages})=self.loan.take_state()else{self.status=CommandIngressStatus::Backpressure(cursor);return Ok(())};
        self.continue_generic_assembly(runtime,incoming,(active,pages),effects,identity,cx).await
    }

    async fn continue_generic_assembly<PA:PluginApp>(&mut self,runtime:&PluginRuntime<PA>,incoming:&mut Option<(CommandPageCursor,FixedCommandPage)>,assembly:(CommandPageCursor,CommandPageSet),effects:&mut Vec<Effect>,identity:&mut EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
        let(active,pages)=assembly;self.loan.put_state(Some(CommandIngressOwner::GenericAssembly{cursor:active,pages}));
        let Some((cursor,_))=incoming.as_ref()else{return Ok(())};let cursor=cursor.clone();
        let Some(CommandIngressOwner::GenericAssembly{pages,..})=self.loan.state_mut()else{unreachable!()};
        if cursor.page_index as usize!=pages.len(){self.status=CommandIngressStatus::Fault{cursor,fault:b"plugin.command-page-order".to_vec()};if let Some(slot)=self.loan.state_slot(){retire_command_ingress(slot,cx)?;}return Ok(())}
        if cx.should_yield()||cx.fuel_remaining()==0{self.status=CommandIngressStatus::Backpressure(cursor);return Ok(())}
        let turn=pages.capture_source_step(incoming,cx.retained_grant());let progress=match &turn.result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));cx.consume_retained(progress)?;turn.result?;
        if incoming.is_some(){self.status=CommandIngressStatus::Backpressure(cursor);return Ok(())}
        if let Some(CommandIngressOwner::GenericAssembly{cursor:active,..})=self.loan.state_mut(){active.page_index=cursor.page_index;}
        self.status=CommandIngressStatus::PageAccepted(cursor.clone());
        if cursor.page_index.checked_add(1)!=Some(cursor.page_count){return Ok(())}
        let Some(CommandIngressOwner::GenericAssembly{pages,..})=self.loan.take_state()else{unreachable!()};
        match semio_framework::kernel::PagedCommand::try_from_pages(pages){Ok(command)=>{let mut exchange=semio_plugin_runtime_ops::ops_ingress::OriginalCommandExchangeState::empty();let(witness,selection,picker)=generic_command_demands(cursor.kind,cursor.metadata,COMMAND_COMMIT_WITNESS_NEGOTIATED,COMMAND_WINDOW_SELECTION_NEGOTIATED,COMMAND_PICKER_CUSTODY_NEGOTIATED).expect("validated generic demand remains immutable across pages");exchange.commit_witness=witness;exchange.window_selection=selection;exchange.picker_custody=picker;self.loan.put_state(Some(CommandIngressOwner::Generic{cursor:cursor.clone(),command:Some((cursor.seq,semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::Encoded(command))),exchange:Some(exchange),exchange_close:None,output:None,output_close:None}))},Err((fault,pages))=>{self.loan.put_state(Some(CommandIngressOwner::GenericAssembly{cursor:cursor.clone(),pages}));self.status=CommandIngressStatus::Fault{cursor,fault:semio_framework_diagnostic::encode_fault_bytes(&fault)};return Ok(())}}
        self.exchange_generic(runtime,effects,identity,cx).await
    }

    /// 🏁️ Reports the status while an owner is retained and parks the owner in the live slot with its exact lifetime.
    fn finish(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<CommandIngressStatus,semio_framework_job::OriginalTurnFailure>{
        let status=std::mem::replace(&mut self.status,CommandIngressStatus::Idle);let status=command_ingress_while_owned(status,self.loan.state().map(command_ingress_owner_cursor));self.loan.clear_empty_entry(cx)?;self.loan.restore()?;Ok(status)
    }
}

#[cfg(test)]
#[path = "🧪️tests/⏳️maintenance-wait/🦀️.rs"]
mod maintenance_wait_tests;

#[cfg(test)]
#[path = "🧪️tests/💓️liveness/🦀️.rs"]
mod liveness_tests;
