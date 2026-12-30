//! 🎟️ Fixture dispatch, steps and document loading: the fixture action dispatch, the mounted policy, retained turn and step context, the fixture step outcome, the document load helpers, the typing run, the maintenance pressure drain and the genesis children assertions. See [`super`].

use super::*;

/// ⏳️ One initiating native event's business stock and wall lifetime, mirrored from `NativeFrameRootPolicyV1::initiating_event` (total minus retirement reserve): the host debits ONE such lifetime across all turns; per-turn renewal alone would regrant it.
pub struct HostLifetimeStock;
impl HostLifetimeStock{
    pub const FUEL:u64=67_108_864-8_388_608;
    pub const ITEMS:usize=33_554_432-4_194_304;
    pub const COPY_BYTES:usize=536_870_912-8_388_608;
    pub const CAPACITY_BYTES:usize=268_435_456-4_194_304;
    pub const RELEASE_BYTES:usize=536_870_912-268_435_456;
    pub const ELAPSED:std::time::Duration=std::time::Duration::from_secs(30);
}

struct HostLifetime{started:std::time::Instant,work_start:u128,progress_start:semio_framework_value::RetainedCloneProgress}
impl HostLifetime {
    fn start(cx: &semio_framework_job::StepContext<'_>) -> Self {
        Self { started: std::time::Instant::now(), work_start: cx.original_work_units_spent(), progress_start: cx.retained_progress() }
    }
}
thread_local!{static HOST_LIFETIME:std::cell::RefCell<Option<HostLifetime>>=const{std::cell::RefCell::new(None)};}

/// 🔒️ Disarms the host lifetime when the law that armed it ends, also on unwind.
pub struct HostLifetimeGuard(());
impl Drop for HostLifetimeGuard{fn drop(&mut self){let _=HOST_LIFETIME.try_with(|slot|slot.borrow_mut().take());}}

/// ⏳️ Arms the host lifetime on this thread: from now on every fixture turn renewal debits one native initiating-event stock ([`HostLifetimeStock`]) of work, retained currencies and wall time, and refuses a turn the host would not issue.
pub fn arm_host_lifetime(cx:&semio_framework_job::StepContext<'_>)->HostLifetimeGuard{
    HOST_LIFETIME.with(|slot|*slot.borrow_mut()=Some(HostLifetime::start(cx)));
    HostLifetimeGuard(())
}

thread_local!{static HOST_TURN_GRANT:std::cell::Cell<Option<RetainedCloneGrant>>=const{std::cell::Cell::new(None)};}

/// 🔒️ Disarms the host turn grant when the law that armed it ends, also on unwind.
pub struct HostTurnGrantGuard(());
impl Drop for HostTurnGrantGuard{fn drop(&mut self){let _=HOST_TURN_GRANT.try_with(|slot|slot.set(None));}}

/// 🌐️ Narrows every fixture turn renewal on this thread to the per-turn grant `grant` a host issues (the browser's is far below the native fixture's), while the lifetime stock stays the fixture's.
pub fn arm_host_turn_grant(grant:RetainedCloneGrant)->HostTurnGrantGuard{HOST_TURN_GRANT.with(|slot|slot.set(Some(grant)));HostTurnGrantGuard(())}

thread_local!{static HOST_WORKER_TURNS:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}

/// 🔒️ Returns the fixture to one worker step per turn when the law that armed longer turns ends, also on unwind.
pub struct HostWorkerTurnsGuard(());
impl Drop for HostWorkerTurnsGuard{fn drop(&mut self){let _=HOST_WORKER_TURNS.try_with(|slot|slot.set(false));}}

/// 🏃️ Lends every fixture publication turn on this thread the worker turn a browser host allows; without it a turn holds one worker step, so a law can stop an operation between steps.
pub fn arm_host_worker_turns()->HostWorkerTurnsGuard{HOST_WORKER_TURNS.with(|slot|slot.set(true));HostWorkerTurnsGuard(())}

/// 🏃️ Whether browser-sized worker turns are armed on this thread.
pub fn host_worker_turns_armed()->bool{HOST_WORKER_TURNS.with(|slot|slot.get())}

/// 🌐️ Whether a host turn grant is armed on this thread.
pub fn host_turn_grant_armed()->bool{HOST_TURN_GRANT.with(|slot|slot.get().is_some())}

struct HostTurnFuel{fuel:u64,last_spent:Option<u128>,peak:u128,turns:usize}
thread_local!{static HOST_TURN_FUEL:std::cell::RefCell<Option<HostTurnFuel>>=const{std::cell::RefCell::new(None)};}

/// ⛽️ Disarms the host turn fuel when the law that armed it ends, also on unwind.
pub struct HostTurnFuelGuard(());
impl Drop for HostTurnFuelGuard{fn drop(&mut self){let _=HOST_TURN_FUEL.try_with(|slot|slot.borrow_mut().take());}}
impl HostTurnFuelGuard{
    /// 📏️ The most original work any one renewed turn spent since this guard was armed; the turn that is still running is counted at the next renewal or by [`Self::settle`].
    pub fn peak_turn_work(&self)->u128{HOST_TURN_FUEL.with(|slot|slot.borrow().as_ref().map_or(0,|armed|armed.peak))}
    /// 🔢️ How many turns were renewed since this guard was armed.
    pub fn turns(&self)->usize{HOST_TURN_FUEL.with(|slot|slot.borrow().as_ref().map_or(0,|armed|armed.turns))}
    /// 🧾️ Counts the work of the turn that is still running as a finished turn.
    pub fn settle(&self,cx:&semio_framework_job::StepContext<'_>){HOST_TURN_FUEL.with(|slot|if let Some(armed)=slot.borrow_mut().as_mut(){if let Some(last)=armed.last_spent{armed.peak=armed.peak.max(cx.original_work_units_spent().saturating_sub(last))}armed.last_spent=Some(cx.original_work_units_spent())})}
}

/// ⛽️ Replaces the fixture's per-turn fuel on this thread by the fuel a host turn really grants (the browser shard grants 50,000,000, the native fixture 2,000,000) and meters the original work every renewed turn spends, so a law can bound one turn's work and not only the whole operation's.
pub fn arm_host_turn_fuel(fuel:u64)->HostTurnFuelGuard{HOST_TURN_FUEL.with(|slot|*slot.borrow_mut()=Some(HostTurnFuel{fuel,last_spent:None,peak:0,turns:0}));HostTurnFuelGuard(())}

fn host_lifetime_refusal(message:&'static str)->semio_framework_value::ValueError{semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,message)}

/// 🧾️ Ends the previous fixture call's turn the way the host does when it drops a turn's context: the open original receiving scope is settled against a semantic receipt equal to its accepted physical spend, so the next call opens a fresh scope that owes nothing.
pub fn fixture_end_turn(cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_value::ValueError>{cx.settle_receiving_scope()}

/// 🎫️ Issues the Source its successor stock for the next host event like the actor succession does: identity, clock, deadline and every live claim stay while the stock is funded again, so a run spanning many events draws on one fresh stock per event and not on one lifetime stock.
pub fn fixture_succeed_event_stock(cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant)->Result<(),semio_framework_value::ValueError>{
    semio_framework_job::testkit::issue_initiating_event(cx,grant)?;
    semio_framework_job::testkit::succeed_event_stock(cx,grant)
}

fn validate_host_lifetime(cx: &semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_value::ValueError> {
    HOST_LIFETIME.with(|slot|{
        let slot=slot.borrow();let Some(lifetime)=slot.as_ref() else{return Ok(())};
        if std::env::var_os("SEMIO_DEBUG_NOWALL").is_some(){return Ok(())}
        if lifetime.started.elapsed()>HostLifetimeStock::ELAPSED{return Err(host_lifetime_refusal("host lifetime deadline exhausted: the native initiating event allows 30 s"))}
        if cx.original_work_units_spent().saturating_sub(lifetime.work_start)>u128::from(HostLifetimeStock::FUEL){return Err(host_lifetime_refusal("host lifetime fuel exhausted across fixture turns"))}
        let spent=cx.retained_progress();let before=lifetime.progress_start;
        let delta=semio_framework_value::RetainedCloneProgress{copied_items:spent.copied_items.saturating_sub(before.copied_items),copied_bytes:spent.copied_bytes.saturating_sub(before.copied_bytes),retained_capacity_bytes:spent.retained_capacity_bytes.saturating_sub(before.retained_capacity_bytes),released_bytes:spent.released_bytes.saturating_sub(before.released_bytes)};
        if delta.copied_items>HostLifetimeStock::ITEMS||delta.copied_bytes>HostLifetimeStock::COPY_BYTES||delta.retained_capacity_bytes>HostLifetimeStock::CAPACITY_BYTES||delta.released_bytes>HostLifetimeStock::RELEASE_BYTES{return Err(host_lifetime_refusal("host lifetime retained stock exhausted across fixture turns"))}
        Ok(())
    })
}

/// 📬️ Moves to the next archive command, each of which the host sends as its own sequenced request with its own successor
/// stock; an armed host lifetime meter restarts with it.
fn next_archive_host_event(cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_value::ValueError> {
    let armed = HOST_LIFETIME.with(|slot| slot.borrow().is_some());
    fixture_end_turn(cx)?;
    validate_host_lifetime(cx)?;
    let grant = OriginalFixtureCaller::event_stock();
    if semio_framework_job::testkit::return_budget_is_bound(cx) {
        fixture_succeed_event_stock(cx, grant)?;
    } else {
        semio_framework_job::testkit::issue_initiating_event(cx, grant)?;
    }
    if armed {
        HOST_LIFETIME.with(|slot| *slot.borrow_mut() = Some(HostLifetime::start(cx)));
    }
    Ok(())
}

/// 🔁️ Renews one fixture turn like the host issues it: fuel and grant are restored per turn, but an armed [`arm_host_lifetime`] first refuses the turn once the lifetime stock is spent or the lifetime wall clock has run out.
pub fn fixture_renew_turn(cx:&mut semio_framework_job::StepContext<'_>,fuel:u64,grant:RetainedCloneGrant)->Result<(),semio_framework_value::ValueError>{
    fixture_end_turn(cx)?;
    let fuel=HOST_TURN_FUEL.with(|slot|slot.borrow_mut().as_mut().map_or(fuel,|armed|{let spent=cx.original_work_units_spent();if let Some(last)=armed.last_spent{armed.peak=armed.peak.max(spent.saturating_sub(last))}armed.last_spent=Some(spent);armed.turns+=1;armed.fuel}));
    let grant=HOST_TURN_GRANT.with(|slot|slot.get()).map_or(grant,|host|RetainedCloneGrant{maximum_items:grant.maximum_items.min(host.maximum_items),maximum_copy_bytes:grant.maximum_copy_bytes.min(host.maximum_copy_bytes),maximum_capacity_bytes:grant.maximum_capacity_bytes.min(host.maximum_capacity_bytes),maximum_release_bytes:grant.maximum_release_bytes.min(host.maximum_release_bytes),maximum_depth:grant.maximum_depth.min(host.maximum_depth)});
    validate_host_lifetime(cx)?;
    if semio_framework_job::testkit::return_source_pinned(cx).is_some() {
        return semio_framework_job::testkit::renew_pinned_turn(cx, fuel, grant);
    }
    semio_framework_job::testkit::renew_turn(cx,fuel,grant)
}

/// 🪪️ Pays every birth the runtime performs while opening an instance through the SAME routine, `PluginApp::advance_instance_birth`: fixture constructors skip that opening, so a typed action could never obtain its cancellation lease.
pub fn ensure_fixture_cancellation_issuer<P:PluginApp>(app:&mut P,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
    let fuel = OriginalFixtureCaller::turn_fuel();
    let (grant, _) = cx.original_turn_ceiling();
    let (instance_id,actor)=app.birth_identity().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original fixture app has no bound instance identity to be born under"))?;
    let mut birth=semio_plugin_reactor_app::InstanceBirth::default();
    let mut paid=Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original fixture cancellation issuer birth exceeded its authored turn bound").into());
    for _ in 0..OriginalFixtureCaller::maximum_turns(){
        if let Err(failure) = fixture_renew_turn(cx, fuel, grant) { paid = Err(failure.into()); break; }
        match app.advance_instance_birth(&mut birth,instance_id,&actor,cx){Ok(false)=>{}Ok(true)=>{paid=Ok(());break}Err(failure)=>{paid=Err(failure);break}}
    }
    for _ in 0..OriginalFixtureCaller::maximum_turns(){
        if birth.construction.terminal_is_empty(){return paid}
        birth.construction.close_step(cx)?;
    }
    Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original fixture birth admission exceeded its authored retirement bound").into())
}

/// 🏠️ Starts the next host Interactive turn on the caller's one long-lived context: the turn fuel, the turn grant ceiling and the payload page grant are renewed exactly as the host does before every guest turn, so a loop that polls a bounded operation (`advance_typed_operation_publication`, a reserved mount, a lifecycle poll) never starves on what the previous poll spent.
pub fn fixture_next_host_turn(cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_value::ValueError>{
    fixture_end_turn(cx)?;
    let issued=cx.original_turn_ceiling().0;let remaining=cx.original_total_retained_grant();
    let grant=RetainedCloneGrant{maximum_items:issued.maximum_items.min(remaining.maximum_items),maximum_copy_bytes:issued.maximum_copy_bytes.min(remaining.maximum_copy_bytes),maximum_capacity_bytes:issued.maximum_capacity_bytes.min(remaining.maximum_capacity_bytes),maximum_release_bytes:issued.maximum_release_bytes.min(remaining.maximum_release_bytes),maximum_depth:issued.maximum_depth.min(remaining.maximum_depth)};
    fixture_renew_turn(cx,OriginalFixtureCaller::turn_fuel(),grant)?;
    semio_framework_job::testkit::renew_payload_page_grant(cx);
    Ok(())
}

/// 🎫️ Starts the next host turn of a law that spans many turns: once half of the event's stock is spent, a new host event brings its own, as every native event does.
pub fn fixture_next_event_turn(cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_value::ValueError>{
    let (stock,left)=(OriginalFixtureCaller::event_stock(),cx.original_total_retained_grant());
    if left.maximum_items>=stock.maximum_items/2&&left.maximum_copy_bytes>=stock.maximum_copy_bytes/2&&left.maximum_capacity_bytes>=stock.maximum_capacity_bytes/2&&left.maximum_release_bytes>=stock.maximum_release_bytes/2{return fixture_next_host_turn(cx)}
    fixture_end_turn(cx)?;
    if semio_framework_job::testkit::return_budget_is_bound(cx){fixture_succeed_event_stock(cx,stock)?}else{semio_framework_job::testkit::issue_initiating_event(cx,stock)?}
    fixture_renew_turn(cx,OriginalFixtureCaller::turn_fuel(),stock)?;
    semio_framework_job::testkit::renew_payload_page_grant(cx);
    Ok(())
}

/// 🧪 Settles one reserved admission of `app` with every job step and commit unit funded by its own [`fixture_next_host_turn`], the way the reactor issues one turn per unit.
pub async fn settle_framework_reserved_admission<A:semio_plugin_decl_app::ArtifactApp,M:store::ReferenceSpaceMember+store::MemberFactory+Send+'static>(app:&mut semio_plugin_instance_app::VcsArtifactApp<A,M>,admitted:semio_framework::kernel::InvocationResult,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework::kernel::InvocationResult,semio_framework_job::OriginalTurnFailure>{
    semio_plugin_instance_app::settle_framework_reserved_admission(app,admitted,cx,&mut fixture_next_host_turn).await
}

/// 🔬️ [`settle_framework_reserved_admission`] that also answers how many host turns the reserved job drive and its commit were issued, and how many of them were job step crossings.
pub async fn settle_framework_reserved_admission_counted<A:semio_plugin_decl_app::ArtifactApp,M:store::ReferenceSpaceMember+store::MemberFactory+Send+'static>(app:&mut semio_plugin_instance_app::VcsArtifactApp<A,M>,admitted:semio_framework::kernel::InvocationResult,cx:&mut semio_framework_job::StepContext<'_>)->Result<(semio_framework::kernel::InvocationResult,usize,usize),semio_framework_job::OriginalTurnFailure>{
    let mut turns=0usize;
    let (settled,steps)=semio_plugin_instance_app::settle_framework_reserved_admission_measured(app,admitted,cx,&mut |cx|{turns+=1;fixture_next_host_turn(cx)}).await?;
    Ok((settled,turns,steps as usize))
}

/// 🎟️ Drives the actual borrowed action endpoint and pays remaining original fixture sources under its authored close loan.
/// 🎫️ Every dispatch is one initiating native event: it is issued [`OriginalFixtureCaller::event_stock`] afresh, as the host births one stock per event, and the previous event must have stayed within its own.
pub async fn dispatch_fixture_action<P:PluginApp>(app:&mut P,action:&str,args:Option<semio_framework_value::DslValue>,meta:&ActionMeta,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>,close_loan:RetainedCloneGrant)->Result<semio_framework::kernel::InvocationResult,semio_framework_job::OriginalTurnFailure>{
    dispatch_fixture_action_turns(app, action, args, meta, identity, cx, close_loan,None,&mut false).await
}

/// 🏁️ Publication turns an overtaking is given: enough for a whole import to land.
const OVERTAKING_TURNS:usize=100_000;

/// 🚦️ Dispatches `action` while whatever is mounted publishes at the action's turn `at`, so the store moves under the input
/// at that boundary. Answers whether the dispatch still had a turn `at`: a law walks `at` upwards until it has none.
pub async fn dispatch_fixture_action_overtaken<P:PluginApp>(app:&mut P,action:&str,args:Option<semio_framework_value::DslValue>,meta:&ActionMeta,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>,close_loan:RetainedCloneGrant,policy:semio_plugin_mounted_owner::MountedOwnerPolicyV1,at:usize)->Result<(semio_framework::kernel::InvocationResult,bool),semio_framework_job::OriginalTurnFailure>{
    let mut overtaken=false;
    let result=dispatch_fixture_action_turns(app, action, args, meta, identity, cx, close_loan,Some((at,policy)),&mut overtaken).await?;
    Ok((result,overtaken))
}

async fn dispatch_fixture_action_turns<P:PluginApp>(app:&mut P,action:&str,args:Option<semio_framework_value::DslValue>,meta:&ActionMeta,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>,close_loan:RetainedCloneGrant,overtake:Option<(usize,semio_plugin_mounted_owner::MountedOwnerPolicyV1)>,overtaken:&mut bool)->Result<semio_framework::kernel::InvocationResult,semio_framework_job::OriginalTurnFailure>{
    semio_framework_job::testkit::issue_initiating_event(cx,OriginalFixtureCaller::event_stock())?;
    let (fresh_fuel,fresh_grant)=(OriginalFixtureCaller::turn_fuel(),cx.original_turn_ceiling().0);
    ensure_fixture_cancellation_issuer(app,cx)?;
    if matches!(action, "copy" | "cut" | "paste") {
        app.history_snapshot().await?;
    }
    let mut original_args=args;let mut original_meta=Some(meta.clone());
    let mut result=Ok(None);
    for turn in 0..OriginalFixtureCaller::maximum_turns(){
        fixture_renew_turn(cx,fresh_fuel,fresh_grant)?;
        if let Some((_,policy))=overtake.filter(|(at,_)|*at==turn){
            crate::artifact_app_laws::advance_registered_typed_operation_within(app,meta.instance_id,policy,identity,cx,OVERTAKING_TURNS).await?;
            *overtaken=true;
            fixture_renew_turn(cx,fresh_fuel,fresh_grant)?;
        }
        semio_framework_job::testkit::renew_payload_page_grant(cx);
        semio_framework_job::StepLedger::clear_silent_gate();
        result=Box::pin(app.handle_action(action,&mut original_args,&mut original_meta,identity,cx)).await;
        if !matches!(result,Ok(None)){break}
        note_action_turn_gate();
        if let Err(failure)=app.maintenance_step(cx,close_loan){result=Err(failure.into());break}
    }
    let stalled = matches!(result, Ok(None)).then(|| format!(
        "original action fixture dispatch exceeded its authored turn bound for {action}: fuel {}, deadline exceeded {}, cancelled {}, decoder {}, args {}, metadata {}, remaining grant {:?}, {}",
        cx.fuel_remaining(), cx.deadline_exceeded(), cx.is_cancelled(), cx.native_receiving_identity().is_some(),
        original_args.is_some(), original_meta.is_some(), cx.retained_grant(), app.typed_operation_diagnostic(),
    ));
    close_fixture_action_inputs(original_args,None,cx,close_loan);
    result?.ok_or_else(|| semio_framework_value::ValueError::new(
        semio_framework_value::ValueRefusalKind::WorkLimit,
        stalled.expect("pending fixture dispatch recorded its original turn"),
    ).into())
}

thread_local!{static ACTION_TURN_GATES:std::cell::RefCell<Vec<String>>=const{std::cell::RefCell::new(Vec::new())};}

fn note_action_turn_gate(){
    let text=semio_framework_job::StepLedger::silent_gate_text();
    let gate=text.strip_prefix("gate=").and_then(|rest|rest.split(' ').next()).unwrap_or("none").to_owned();
    ACTION_TURN_GATES.with(|gates|gates.borrow_mut().push(gate));
}

/// 🔬️ Drains the gate that held each advance without progress of this thread's fixture action dispatches, in order, one entry per advance.
pub fn take_action_turn_gates()->Vec<String>{ACTION_TURN_GATES.with(|gates|std::mem::take(&mut *gates.borrow_mut()))}

/// 🎛️ Dispatches an app command against the mounted owner, preserving the caller's actor and revision.
pub async fn dispatch_fixture_app_command<P: PluginApp>(
    app: &mut P,
    command_id: &str,
    args: Option<semio_framework_value::DslValue>,
    meta: &ActionMeta,
    identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,
    cx: &mut semio_framework_job::StepContext<'_>,
    close_loan: RetainedCloneGrant,
) -> Result<semio_framework::kernel::InvocationResult, semio_framework_job::OriginalTurnFailure> {
    use semio_framework::manifest::{CommandAddress, CommandOwnerAddress};
    semio_framework_job::testkit::issue_initiating_event(cx, OriginalFixtureCaller::event_stock())?;
    let owner = CommandOwnerAddress::App { plugin_id: String::new(), app_id: app.app_id().await.to_owned() };
    let address = CommandAddress { owner, command_id: command_id.to_owned() };
    dispatch_fixture_command(app, &address, args, None, meta, identity, cx, close_loan).await
}

/// 🧭️ Drives the actual addressed command endpoint and pays remaining original fixture sources under its authored close loan.
pub async fn dispatch_fixture_command<P:PluginApp>(app:&mut P,address:&semio_framework::manifest::CommandAddress,args:Option<semio_framework_value::DslValue>,active_mode:Option<&str>,meta:&ActionMeta,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>,close_loan:RetainedCloneGrant)->Result<semio_framework::kernel::InvocationResult,semio_framework_job::OriginalTurnFailure>{
    let (fresh_fuel,fresh_grant)=(OriginalFixtureCaller::turn_fuel(),cx.original_turn_ceiling().0);
    ensure_fixture_cancellation_issuer(app,cx)?;
    let mut original_args=args;let mut original_fault=None;let mut original_meta=Some(meta.clone());
    let mut result=Ok(None);
    for _ in 0..OriginalFixtureCaller::maximum_turns(){
        fixture_renew_turn(cx,fresh_fuel,fresh_grant)?;
        semio_framework_job::testkit::renew_payload_page_grant(cx);
        result=Box::pin(app.handle_command(address,&mut original_args,&mut original_fault,active_mode,false,&mut original_meta,identity,cx)).await;
        if !matches!(result,Ok(None)){break}
        if let Err(failure)=app.maintenance_step(cx,close_loan){result=Err(failure.into());break}
    }
    let stalled = matches!(result, Ok(None)).then(|| format!(
        "original command fixture dispatch exceeded its authored turn bound: fuel {}, deadline exceeded {}, cancelled {}, decoder {}, args {}, metadata {}, remaining grant {:?}, {}",
        cx.fuel_remaining(), cx.deadline_exceeded(), cx.is_cancelled(), cx.native_receiving_identity().is_some(),
        original_args.is_some(), original_meta.is_some(), cx.retained_grant(), app.typed_operation_diagnostic(),
    ));
    close_fixture_action_inputs(original_args,original_fault,cx,close_loan);
    result?.ok_or_else(||semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::WorkLimit,stalled.expect("pending fixture dispatch recorded its original turn")).into())
}

/// 📤️ Exports one media port through the real original-caller loop: each pending turn funds one maintenance step under the authored close loan until the port answers.
pub async fn export_fixture_media<P:PluginApp>(app:&mut P,port:&str,cx:&mut semio_framework_job::StepContext<'_>,close_loan:RetainedCloneGrant)->Result<semio_framework::Media,semio_framework_job::OriginalTurnFailure>{
    let (grant,fuel)=(cx.original_turn_ceiling().0,OriginalFixtureCaller::turn_fuel());
    fixture_renew_turn(cx,fuel,grant)?;
    ensure_fixture_cancellation_issuer(app,cx)?;
    for _ in 0..OriginalFixtureCaller::maximum_turns(){
        fixture_renew_turn(cx,fuel,grant).map_err(semio_framework_job::OriginalTurnFailure::from)?;
        if let Some(media)=app.export_media(port,cx).await?{return Ok(media)}
        if let Err(failure)=app.maintenance_step(cx,close_loan){return Err(failure.into())}
    }
    Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original media export fixture exceeded its authored turn bound").into())
}

/// 💾️ Produces one natural media artifact through the real original caller: each pending host turn funds one maintenance step under the authored close loan until the port answers.
pub async fn produce_fixture_media<P:PluginApp>(app:&mut P,port:&str,owner:&mut semio_os_kernel::io::control::NativeSnapshotEncodeOwner<'_,'_>,cx:&mut semio_framework_job::StepContext<'_>,close_loan:RetainedCloneGrant)->Result<semio_plugin_document_media::MediaArtifact,semio_plugin_decl_app::MediaArtifactOperationFailure>{
    let (grant,fuel)=(cx.original_turn_ceiling().0,OriginalFixtureCaller::turn_fuel());
    for _ in 0..OriginalFixtureCaller::maximum_turns(){
        fixture_renew_turn(cx,fuel,grant).map_err(semio_framework_job::OriginalTurnFailure::from)?;
        if let Some(artifact)=app.produce_media(port,owner,cx).await?{return Ok(artifact)}
        if let Err(failure)=app.maintenance_step(cx,close_loan){return Err(semio_framework_job::OriginalTurnFailure::from(failure).into())}
    }
    Err(semio_framework_job::OriginalTurnFailure::from(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original media production fixture exceeded its authored turn bound")).into())
}

/// 🎬️ Renews the original receiving turn until the foreground media submission yields its handle.
pub async fn submit_fixture_media_export<P:PluginApp>(app:&mut P,port:&str,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_plugin_decl_media::ArtifactMediaExportHandle,semio_framework_job::OriginalTurnFailure>{
    let (grant,fuel)=(cx.original_turn_ceiling().0,OriginalFixtureCaller::turn_fuel());
    fixture_renew_turn(cx,fuel,grant)?;
    ensure_fixture_cancellation_issuer(app,cx)?;
    let mut receiver=None;
    for _ in 0..OriginalFixtureCaller::maximum_turns(){
        fixture_renew_turn(cx,fuel,grant)?;
        if app.submit_media_export(port,&mut receiver,cx).await?{break}
    }
    receiver.ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original media submission fixture exceeded its authored turn bound").into())
}

/// 📡️ Advances one submitted media export to its next poll answer through the real original receiving port.
pub async fn poll_fixture_media_export<P:PluginApp>(app:&mut P,handle:&semio_plugin_decl_media::ArtifactMediaExportHandle,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_plugin_decl_media::ArtifactMediaExportPoll,semio_framework_job::OriginalTurnFailure>{
    let (grant,fuel)=(cx.original_turn_ceiling().0,OriginalFixtureCaller::turn_fuel());
    let mut receiver=None;
    for _ in 0..OriginalFixtureCaller::maximum_turns(){
        fixture_renew_turn(cx,fuel,grant)?;
        if app.poll_media_export(handle.original_loan(),&mut receiver,cx).await?{break}
    }
    receiver.ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original media poll fixture exceeded its authored turn bound").into())
}

/// 📦️ Publishes one completed media export result as the segmented download the host would hand out.
pub async fn retain_fixture_media_export_result<P:PluginApp>(app:&mut P,handle:&semio_plugin_decl_media::ArtifactMediaExportHandle,result:semio_plugin_decl_media::ArtifactMediaExportResult,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_plugin_decl_media::ArtifactMediaExportPublishedStatus,semio_framework_job::OriginalTurnFailure>{
    let (grant,fuel)=(cx.original_turn_ceiling().0,OriginalFixtureCaller::turn_fuel());
    let mut source=Some(semio_plugin_decl_media::ArtifactMediaExportPoll::Complete(result));let mut status=None;
    for _ in 0..OriginalFixtureCaller::maximum_turns(){
        fixture_renew_turn(cx,fuel,grant)?;
        if app.retain_media_export_result(handle.original_loan(),&mut source,&mut status,cx).await?{break}
    }
    status.ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original media download publication fixture exceeded its authored turn bound").into())
}

/// ⬇️ Takes the next segmented download chunk of one retained media export; `None` is the end of the download.
pub async fn take_fixture_media_export_chunk<P:PluginApp>(app:&mut P,handle:&semio_plugin_decl_media::ArtifactMediaExportHandle,terminal:&mut bool,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<Vec<u8>>,semio_framework_job::OriginalTurnFailure>{
    let (grant,fuel)=(cx.original_turn_ceiling().0,OriginalFixtureCaller::turn_fuel());
    let mut receiver=None;
    for _ in 0..OriginalFixtureCaller::maximum_turns(){
        fixture_renew_turn(cx,fuel,grant)?;
        if app.take_media_export_chunk(handle.original_loan(),&mut receiver,terminal,cx).await?{return Ok(receiver)}
    }
    Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original media chunk fixture exceeded its authored turn bound").into())
}

/// 📨️ Exercises the real continuation receiver with one original argument and fault pair.
pub async fn dispatch_fixture_response_action<P:PluginApp>(app:&mut P,action:&str,args:Option<semio_framework_value::DslValue>,fault:Option<semio_framework::Fault>,meta:&mut Option<ActionMeta>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>,close_loan:RetainedCloneGrant)->Result<semio_framework::kernel::InvocationResult,semio_framework_job::OriginalTurnFailure>{
    ensure_fixture_cancellation_issuer(app,cx)?;
    let(mut original_args,mut original_fault)=(args,fault);let mut result=Ok(None);
    for _ in 0..OriginalFixtureCaller::maximum_turns(){result=app.handle_response_action(action,&mut original_args,&mut original_fault,meta,identity,cx).await;if !matches!(result,Ok(None)){break}if let Err(failure)=app.maintenance_step(cx,close_loan){result=Err(failure.into());break}}
    close_fixture_action_inputs(original_args,original_fault,cx,close_loan);
    result?.ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original continuation fixture dispatch exceeded its authored turn bound").into())
}

fn close_fixture_action_inputs(args:Option<semio_framework_value::DslValue>,fault:Option<semio_framework::Fault>,cx:&mut semio_framework_job::StepContext<'_>,close_loan:RetainedCloneGrant){
    use semio_plugin_instance_stores::action_ingress::{ActionIngressRecord,ActionIngressSource};

    if args.is_none() && fault.is_none() { return; }
    let (grant,_) = cx.original_turn_ceiling();
    let fuel = OriginalFixtureCaller::turn_fuel();
    let mut receiving = Some(ActionIngressSource { original_typing_ready:false, original_typing_control_ready:false, original_press_result:None, original_press_selected:false, original_tool_dispatch:None, original_press_tag:None, original_tool_tag:None, original_tool_tag_ready:false, action:None, args, prepared:None, assembled:None, fault });
    let mut original_caller = None;
    let mut admitted = None;
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(cx,fuel,grant).expect("renew the unused action input receiving turn");
        admitted = ActionIngressRecord::receive(&mut receiving,&mut original_caller,cx).expect("original fixture action receiving receipt");
        if admitted.is_some() { break; }
    }
    let mut owner = admitted.expect("the original fixture did not receive its unused inputs within the turn bound");
    owner.finish_parser();
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        if owner.terminal_is_empty() { return; }
        fixture_renew_turn(cx,fuel,grant).expect("renew the unused action input retirement turn");
        cx.with_retained_loan(close_loan,|same|owner.close_original_step(same)).expect("original fixture action unused argument close");
    }
    assert!(owner.terminal_is_empty(),"original fixture action unused source did not complete its paid close");
}

/// 🔬️ Borrows one real app registry publication for a synchronous integration-law closure.
pub async fn with_document_view<A, M, R>(app: &mut VcsArtifactApp<A, M>, inspect: impl for<'a> FnOnce(&semio_plugin_decl_views::ArtifactView<'a, A::Snapshot>) -> R) -> Result<R, semio_framework::Fault>
where
    A: ArtifactApp,
    M: store::ReferenceSpaceMember + store::MemberFactory + Send + 'static,
{
    app.render_ctx().refresh_cache().await?;
    let read = app.stores.store.snapshot_read().map_err(semio_framework_diagnostic::FaultFrom::into_fault)?;
    let (generation, revision) = (app.stores.store.generation_now(), app.stores.store.content_revision());
    if !read.commit_authority_matches(generation, revision) {
        return Err(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("framework.artifact-law.publication-invariant"), "law parent snapshot publication changed before document view capture").with_param("refusalKind", semio_framework_value::ValueRefusalKind::InvariantViolated.as_str()));
    }
    let (_, snapshot, _, history) = app.history.cache.as_ref().ok_or_else(|| semio_plugin_ownership::sdk_fault::plugin_sdk_fault("law document view cache was not prepared"))?;
    if !std::ptr::eq(snapshot.as_ref(), read.get()) {
        return Err(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("framework.artifact-law.publication-invariant"), "law history cache belongs to a different parent snapshot publication").with_param("refusalKind", semio_framework_value::ValueRefusalKind::InvariantViolated.as_str()));
    }
    let view = semio_plugin_decl_views::ArtifactView::with_children(read.get(), history.as_ref(), semio_plugin_decl_views::child_view::ChildContentView::clone(&app.child_composition.child_content_root));
    Ok(inspect(&view))
}

/// 🎟️ The explicit mounted owner policy every testkit fixture instance runs under.
pub fn fixture_mounted_policy() -> semio_plugin_mounted_owner::MountedOwnerPolicyV1 {
    semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT
}

/// 🎟️ One valid original retained turn input for a fixture `Budget`.
pub fn fixture_retained_turn() -> semio_framework::kernel::RetainedTurnInput {
    semio_framework::kernel::RetainedTurnInput { operation: 1, generation: 1, epoch: 1, work: semio_framework::kernel::OriginalActorTurnWork { clock_binding: 1, absolute_deadline_us: u64::MAX, fuel: 1_000_000 }, grant: fixture_mounted_policy().maintenance }
}

/// 🧮️ One fresh unfunded-by-default step context carrying exactly the operation, generation and grant of [`fixture_retained_turn`] (a kernel turn refuses a context its retained input does not name); its sequence and progress cells are leaked, which costs a few bytes per call.
pub fn fixture_step_context() -> semio_framework_job::StepContext<'static> {
    fixture_step_context_for(fixture_retained_turn())
}

/// 🧮️ [`fixture_step_context`] for any retained turn input: the context names exactly that input's operation, generation and grant, so a fixture that funds a turn with a narrower grant (or none) hands the kernel a context that agrees.
pub fn fixture_step_context_for(turn: semio_framework::kernel::RetainedTurnInput) -> semio_framework_job::StepContext<'static> {
    fixture_step_context_funded(turn, 1_000_000)
}

/// 🧮️ [`fixture_step_context_for`] with the turn's own fuel, so a law can open a context with the 50,000,000 units one browser shard turn grants.
pub fn fixture_step_context_funded(turn: semio_framework::kernel::RetainedTurnInput, fuel: u64) -> semio_framework_job::StepContext<'static> {
    let sequence: &'static mut u64 = Box::leak(Box::new(0));
    let progress: &'static mut semio_framework_value::RetainedCloneProgress = Box::leak(Box::default());
    semio_framework_job::StepContext::new(semio_framework_job::OperationId(turn.operation), semio_framework_job::Generation(turn.generation), semio_framework_job::StepBudget::new(fuel, u64::MAX, turn.grant), semio_framework_job::root_cancel_token(), || Some(0), sequence, progress)
}

/// 🌀️ Polls one app's pending effects under a fresh fixture step context, as the refresh poll lane does.
pub async fn fixture_pending_effects<P: PluginApp>(app: &mut P, view: Option<&semio_framework::ViewModel>) -> Result<Option<Vec<semio_framework::kernel::Effect>>, semio_framework_job::OriginalTurnFailure> {
    let mut cx = fixture_step_context();
    app.pending_effects(view, &mut cx).await
}

/// 📒️ One leaked retained-progress cell for a hand-built `StepContext`.
pub fn fixture_progress() -> &'static mut semio_framework_value::RetainedCloneProgress {
    Box::leak(Box::default())
}

/// 🤝️ Resolves a payload-free fixture job outcome (yield, cancelled or empty completion) from its descriptor.
pub fn fixture_job_outcome<'a>(descriptor: &'a semio_framework_job::JobOutcomeDescriptor) -> Result<semio_framework_job::JobOutcomeView<'a>, semio_framework_value::ValueError> {
    match descriptor.kind() {
        semio_framework_job::JobOutcomeKind::Yield => descriptor.yielded(),
        semio_framework_job::JobOutcomeKind::Cancelled => descriptor.cancelled(),
        semio_framework_job::JobOutcomeKind::Complete => descriptor.complete(None, None),
        _ => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "fixture job lends no payload outcome")),
    }
}

/// 📬️ Everything a fixture test reads from one lent job outcome; payload bytes are copied out, the payload itself stays in the job's custody.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FixtureStepOutcome {
    Idle,
    Yield,
    Preview(Vec<u8>),
    Checkpoint { applied_progress: u64, state: Vec<u8> },
    Complete { state: Vec<u8>, output: Vec<u8> },
    Cancelled,
    Fault(Vec<u8>),
}

/// 📖️ Concatenates every page of one retained payload.
pub fn fixture_payload_bytes(payload: &semio_framework_job_payload::RetainedJobPayload) -> Vec<u8> {
    (0..payload.page_count()).filter_map(|index| payload.page(index)).flatten().copied().collect()
}

/// ▶️ Drives one job turn and summarises the lent outcome so the borrow ends before the test touches the job again.
pub fn fixture_step<J: semio_framework_job::InteractiveJob + ?Sized>(job: &mut J, cx: &mut semio_framework_job::StepContext<'_>, origin: &mut semio_framework_job::OriginalJobReturnReceiver) -> FixtureStepOutcome {
    use semio_framework_job::JobOutcomeBorrow as B;
    let mut verdict = None;
    semio_framework_job::testkit::renew_payload_page_grant(cx);
    let semio_framework_job::OriginalJobReturn::Outcome(reply) = semio_framework_job::drive_step(job, cx, origin, "fixture_step", semio_framework_job::InteractiveStage::InteractiveStep, &mut verdict).expect("fixture job step") else { return FixtureStepOutcome::Idle };
    let summary = match reply.original() {
        None => FixtureStepOutcome::Idle,
        Some(B::Yield { .. }) => FixtureStepOutcome::Yield,
        Some(B::PreviewReady { payload, .. }) => FixtureStepOutcome::Preview(fixture_payload_bytes(payload)),
        Some(B::CheckpointReady { state, applied_progress, .. }) => FixtureStepOutcome::Checkpoint { applied_progress: *applied_progress, state: fixture_payload_bytes(state) },
        Some(B::Complete { state, output, .. }) => FixtureStepOutcome::Complete { state: state.map(fixture_payload_bytes).unwrap_or_default(), output: output.map(fixture_payload_bytes).unwrap_or_default() },
        Some(B::Cancelled { .. }) => FixtureStepOutcome::Cancelled,
        Some(B::Fault { detail, .. }) => FixtureStepOutcome::Fault(fixture_payload_bytes(detail)),
    };
    let mut returned = Some(reply.into_descriptor());
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        if returned.is_none() { break }
        origin.receive_outcome(cx, &mut returned).expect("fixture outcome receipt");
    }
    assert!(returned.is_none(), "fixture outcome was not received within the authored turn bound");
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        if origin.acknowledge_outcome(cx).expect("fixture outcome acknowledgement") { return summary }
    }
    panic!("fixture outcome was not acknowledged within the authored turn bound")
}

/// 🎟️ Lends a live original caller's own Work (the `native_encoder_work` snapshot of its step context) to every native hop of an authoring identity, exactly as the production reserved-commit route does; the caller charges `performed()` back with `consume_fuel`.
pub struct CallerIdentityWork<'w>(pub &'w mut semio_framework_job::NativeEncoderWork);
impl semio_os_kernel::os_vcs::io::binary::entity_identity::control::IdentityWorkLender for CallerIdentityWork<'_> {
    fn lend(&mut self, control: &mut semio_framework_value::NativeEncodeControl<'_>, operation: &mut dyn FnMut(&mut semio_framework_value::NativeEncodeControl<'_>) -> Result<(), semio_framework_value::ValueError>) -> Result<(), semio_framework_value::ValueError> {
        self.0.lend(control, |control| operation(control))
    }
}

pub use semio_os_kernel::os_vcs::io::binary::entity_identity::testing::{bare_identity, fixture_identity};

/// 🛬️ The archive operation a law's whole-document load runs under: bit 61 alone, below the restore (62) and cold-pair
/// (63) namespaces.
pub const LAW_DOCUMENT_LOAD_OPERATION: u64 = 1 << 61;

/// 🛬️ Admits one whole-document archive load under `operation`, renewing fixture turns until the original admission has funded every step of its handoff.
pub fn admit_document_archive_load<P: PluginApp>(app: &mut P, operation: u64, archive: protocol::DocumentArchivePack, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
    admit_archive_replacement(app, operation, archive, false, cx)
}

/// 🪪️ Admits a copied archive into the fixture's distinct destination identity.
pub fn admit_document_archive_copy<P: PluginApp>(app: &mut P, operation: u64, archive: protocol::DocumentArchivePack, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
    admit_archive_replacement(app, operation, archive, true, cx)
}

fn admit_archive_replacement<P: PluginApp>(app: &mut P, operation: u64, mut archive: protocol::DocumentArchivePack, copy: bool, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
    let mut admission = semio_plugin_runtime_ops::ops_document::OriginalDocumentArchiveAdmission::empty();
    next_archive_host_event(cx)?;
    let fresh = OriginalFixtureCaller::turn_fuel();
    let (fresh_grant, _) = cx.original_turn_ceiling();
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(cx, fresh, fresh_grant)?;
        let admitted = if copy {
            PluginApp::begin_document_archive_copy(app, operation, &mut archive, None, &mut admission, cx)?
        } else {
            PluginApp::begin_document_archive_load(app, operation, &mut archive, &mut admission, cx)?
        };
        if admitted { return Ok(()) }
    }
    Err(semio_framework_value::ValueError::invariant("the archive admission exceeded its original caller bound").into())
}

/// 🔎️ Admits a real strict archive inspection under its host operation.
pub fn admit_document_archive_inspection<P: PluginApp>(app: &mut P, operation: u64, mut archive: protocol::DocumentArchivePack, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
    let mut admission = semio_plugin_runtime_ops::ops_document::OriginalDocumentArchiveAdmission::empty();
    next_archive_host_event(cx)?;
    let fresh = OriginalFixtureCaller::turn_fuel();
    let (fresh_grant, _) = cx.original_turn_ceiling();
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(cx, fresh, fresh_grant)?;
        if PluginApp::begin_document_archive_inspection(app, operation, &mut archive, None, &mut admission, cx)? { return Ok(()) }
    }
    Err(semio_framework_value::ValueError::invariant("the archive inspection admission exceeded its original caller bound").into())
}

/// 🔀️ Admits one whole-document archive merge under `operation`, renewing fixture turns until the original admission has funded every step of its handoff.
pub fn admit_document_archive_merge<P: PluginApp>(app: &mut P, operation: u64, mut archive: protocol::DocumentArchivePack, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
    let mut admission = semio_plugin_runtime_ops::ops_document::OriginalDocumentArchiveAdmission::empty();
    let fresh = OriginalFixtureCaller::turn_fuel();
    let (fresh_grant, _) = cx.original_turn_ceiling();
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(cx, fresh, fresh_grant)?;
        if PluginApp::begin_document_archive_merge(app, operation, &mut archive, &mut admission, cx)? { return Ok(()) }
    }
    Err(semio_framework_value::ValueError::invariant("the archive merge admission exceeded its original caller bound").into())
}

/// 🛬️ Loads `files` into `app` the only way a whole document loads (`📓️api-stepped-document-load.md` §4): the pair is
/// stamped with the live store's identity — exactly what the runtime does to an `Effect::LoadDocument` — admitted as a
/// whole-document archive load (`members: []`), polled to its terminal state over real polls and acknowledged. A load
/// that does not land answers its own fault.
pub async fn load_document<A, M>(app: &mut VcsArtifactApp<A, M>, files: &store::os_store::serialization::ArtifactPackFiles, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<(),semio_framework_job::OriginalTurnFailure>
where
    A: ArtifactApp,
    M: store::ReferenceSpaceMember + store::MemberFactory + Send + 'static,
{
    let archive = PluginApp::document_load_archive(app, files)?;
    admit_document_archive_load(app, LAW_DOCUMENT_LOAD_OPERATION, archive, cx)?;
    settle_document_archive_load(app, LAW_DOCUMENT_LOAD_OPERATION, identity, cx).await
}

/// 📜️ The version-1 memberless folder archive of `files`: version octet, minimally framed Pack and SPR, one zero member octet.
fn folder_archive_bytes(files: &store::os_store::serialization::ArtifactPackFiles) -> Vec<u8> {
    fn frame(bytes: &mut Vec<u8>, field: &[u8]) {
        let mut length = field.len();
        while length >= 128 {
            bytes.push((length & 127) as u8 | 128);
            length >>= 7;
        }
        bytes.push(length as u8);
        bytes.extend_from_slice(field);
    }
    let mut bytes = vec![1u8];
    frame(&mut bytes, &files.pack);
    frame(&mut bytes, &files.spr);
    bytes.push(0);
    bytes
}

/// 🪟️ Loads `files` the way the host reopens a folder document whose archive exceeds one retained turn grant: the sealed version-1 archive crosses the bounded paged ingress one page per turn, and only the verified original pages enter the app's paged load registry, which then settles like [`load_document`].
pub async fn load_paged_document<A, M>(app: &mut VcsArtifactApp<A, M>, files: &store::os_store::serialization::ArtifactPackFiles, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<(),semio_framework_job::OriginalTurnFailure>
where
    A: ArtifactApp,
    M: store::ReferenceSpaceMember + store::MemberFactory + Send + 'static,
{
    use protocol::channel::archive_ingress::{DocumentArchiveIngressLimits, DocumentArchiveIngressSeal, PagedDocumentArchiveIngress, DOCUMENT_ARCHIVE_INGRESS_PAGE_BYTES};
    let bytes = folder_archive_bytes(files);
    let seal = DocumentArchiveIngressSeal { bytes: bytes.len(), sha256: semio_framework_hash::Sha256::digest(&bytes) };
    let limits = DocumentArchiveIngressLimits { archive_bytes: bytes.len(), pack_bytes: files.pack.len(), spr_bytes: files.spr.len() };
    let mut ingress = PagedDocumentArchiveIngress::new(seal, limits)?;
    let mut verified = None;
    let fresh = OriginalFixtureCaller::turn_fuel();
    let (fresh_grant, _) = cx.original_turn_ceiling();
    next_archive_host_event(cx)?;
    let mut idle = 0usize;
    while verified.is_none() {
        fixture_renew_turn(cx, fresh, fresh_grant)?;
        let accepted = ingress.accepted();
        let outcome = if !ingress.ready() {
            let page = &bytes[accepted..bytes.len().min(accepted + DOCUMENT_ARCHIVE_INGRESS_PAGE_BYTES)];
            let grant = cx.retained_grant();
            if accepted < bytes.len() {
                cx.with_original_effect(grant, |_, effect| ingress.step(accepted, page, effect))?.map(|(turn, work)| (turn.result, work))
            } else {
                cx.with_original_effect(grant, |_, effect| ingress.finish(effect))?.map(|(turn, work)| (turn.result, work))
            }
        } else {
            let grant = cx.retained_grant();
            match cx.with_original_effect(grant, |_, effect| ingress.take_verified(effect))? {
                Some((transfer, work)) => {
                    cx.consume_work(work);
                    if let Some((taken, progress)) = transfer? {
                        verified = Some(taken);
                        cx.consume_retained(progress)?;
                    }
                    None
                }
                None => None,
            }
        };
        if let Some((result, work)) = outcome {
            cx.consume_work(work);
            match result {
                Ok(progress) => cx.consume_retained(progress)?,
                Err(error) => {
                    cx.consume_retained(error.retained_progress())?;
                    return Err(error.into());
                }
            }
        }
        idle = if ingress.accepted() > accepted || ingress.ready() || verified.is_some() { 0 } else { idle + 1 };
        if idle >= LAW_DOCUMENT_LOAD_MAXIMUM_IDLE_TURNS {
            return Err(semio_framework_value::ValueError::invariant("the paged archive ingress made no progress within its original caller bound").into());
        }
    }
    let document = PluginApp::document_identity(app).ok_or_else(|| semio_framework_value::ValueError::invariant("paged fixture lacks its document identity"))?;
    let witness = PluginApp::document_witness_state(app).ok_or_else(|| semio_framework_value::ValueError::invariant("paged fixture lacks its document witness"))?;
    let folder_identity = protocol::channel::archive_ingress::FolderDocumentIdentity::from_label(&document, witness).ok_or_else(|| semio_framework_value::ValueError::invariant("paged fixture document identity is outside folder grammar"))?;
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(cx, fresh, fresh_grant)?;
        let grant = cx.retained_grant();
        let Some((bound, work)) = cx.with_original_effect(grant, |_, effect| verified.as_mut().expect("verified fixture owner").bind_folder_identity(&folder_identity, effect))? else { continue };
        cx.consume_work(work);
        if let Some(progress) = bound? { cx.consume_retained(progress)?; break; }
    }
    if verified.as_ref().is_none_or(|owner| !owner.folder_identity_bound()) { return Err(semio_framework_value::ValueError::invariant("paged fixture identity exceeded its original caller bound").into()); }
    let mut admitted = false;
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(cx, fresh, fresh_grant)?;
        if PluginApp::begin_paged_document_archive_load(app, LAW_DOCUMENT_LOAD_OPERATION, &mut verified, cx)? {
            admitted = true;
            break;
        }
    }
    if !admitted {
        return Err(semio_framework_value::ValueError::invariant("the paged archive admission exceeded its original caller bound").into());
    }
    settle_document_archive_load(app, LAW_DOCUMENT_LOAD_OPERATION, identity, cx).await
}

/// 🚪️ Plays the host for a command's published whole-document replacements: every `Effect::LoadDocument` of `effects` (a settled [`TypedOperationFixtureReceipt`]'s) crosses the document archive door through [`load_document`], in publication order, and the other effects are left to the caller. A command never replaces its own document, it only publishes the effect (`📓️api-stepped-document-load.md` §4), so a law that asserts the loaded document must apply the publication itself. Answers how many documents loaded. Each load future lives on the heap (`Box::pin`): an unoptimised caller would otherwise build the whole nested archive-load state machine as one stack temporary inside the law thread's frame.
pub async fn load_published_documents<A, M>(app: &mut VcsArtifactApp<A, M>, effects: &[semio_framework::kernel::Effect], identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<usize,semio_framework_job::OriginalTurnFailure>
where
    A: ArtifactApp,
    M: store::ReferenceSpaceMember + store::MemberFactory + Send + 'static,
{
    let mut loaded = 0;
    for effect in effects {
        if let semio_framework::kernel::Effect::LoadDocument { pack, spr } | semio_framework::kernel::Effect::LoadOperationDocument { pack, spr, .. } = effect {
            Box::pin(load_document(app, &store::os_store::serialization::ArtifactPackFiles { pack: pack.clone(), spr: spr.clone(), ops: String::new() }, identity, cx)).await?;
            loaded += 1;
        }
    }
    Ok(loaded)
}

/// 🤝️ Joins `app` to an existing document: the pair keeps its own identity (no live-store stamp), so peers of one shared document report one `document_identity()`.
pub async fn join_document<A, M>(app: &mut VcsArtifactApp<A, M>, files: &store::os_store::serialization::ArtifactPackFiles, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<(),semio_framework_job::OriginalTurnFailure>
where
    A: ArtifactApp,
    M: store::ReferenceSpaceMember + store::MemberFactory + Send + 'static,
{
    let archive = protocol::DocumentArchivePack { parent_pack: files.pack.clone(), parent_spr: files.spr.clone(), members: Vec::new() };
    admit_document_archive_load(app, LAW_DOCUMENT_LOAD_OPERATION, archive, cx)?;
    settle_document_archive_load(app, LAW_DOCUMENT_LOAD_OPERATION, identity, cx).await
}

/// 📊️ What one whole-document load cost: the polls the host spent and the terminal status's `completed` of `total` records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocumentLoadMeasure {
    pub polls: usize,
    pub completed: u64,
    pub total: u64,
}

/// 🧾️ Drives and acknowledges a fixture's admitted archive load on the original caller.
pub async fn settle_document_archive_load<P: PluginApp>(app:&mut P, operation:u64, identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> Result<(),semio_framework_job::OriginalTurnFailure> {
    settle_document_archive_load_measured(app, operation, identity, cx).await.map(|_| ())
}

/// 📊️ [`settle_document_archive_load`] that answers what the load cost, so a law can hold a load to its record budget.
pub async fn settle_document_archive_load_measured<P: PluginApp>(app:&mut P, operation:u64, identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> Result<DocumentLoadMeasure,semio_framework_job::OriginalTurnFailure> {
    settle_document_archive_load_observed(app, operation, identity, cx, |_, _, _| {}).await
}

/// 🔬️ Observes each polled load and its original Work delta before its terminal owner is acknowledged.
pub async fn settle_document_archive_load_observed<P: PluginApp>(app:&mut P, operation:u64, _identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>, mut observe: impl FnMut(&P, &str, u128)) -> Result<DocumentLoadMeasure,semio_framework_job::OriginalTurnFailure> {
    let mut polls = LawDocumentLoadPolls::default();
    let fresh = OriginalFixtureCaller::turn_fuel();
    let (fresh_grant, _) = cx.original_turn_ceiling();
    ensure_fixture_cancellation_issuer(app,cx)?;
    let status = loop {
        let work_before = cx.original_work_units_spent();
        next_archive_host_event(cx)?;
        fixture_renew_turn(cx, fresh, fresh_grant)?;
        cx.consume_fuel(1);let grant=cx.retained_grant();PluginApp::maintenance_step(app,cx,grant)?;
        let stage = cx.stage();
        let status = PluginApp::poll_document_archive_load(app, operation, &mut bare_identity(),cx).await?;
        observe(app, stage, cx.original_work_units_spent().checked_sub(work_before).expect("original Work ledger remains cumulative across fixture turns"));
        let running = law_load_running(&status, &mut polls).map_err(|fault| semio_framework::Fault::from(format!("{} [{}]", fault.message, super::fixture_document_load_diagnostic(app, cx))))?;
        if !running {
            break status;
        }
    };
    next_archive_host_event(cx)?;
    PluginApp::acknowledge_document_archive_load(app, operation)?;
    validate_host_lifetime(cx)?;
    let measure = DocumentLoadMeasure { polls: polls.total, completed: status.completed, total: status.total };
    law_load_outcome(status)?;
    Ok(measure)
}

/// 📊️ [`load_document`] that answers what the load cost.
pub async fn load_document_measured<A, M>(app: &mut VcsArtifactApp<A, M>, files: &store::os_store::serialization::ArtifactPackFiles, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<DocumentLoadMeasure,semio_framework_job::OriginalTurnFailure>
where
    A: ArtifactApp,
    M: store::ReferenceSpaceMember + store::MemberFactory + Send + 'static,
{
    let archive = PluginApp::document_load_archive(app, files)?;
    admit_document_archive_load(app, LAW_DOCUMENT_LOAD_OPERATION, archive, cx)?;
    settle_document_archive_load_measured(app, LAW_DOCUMENT_LOAD_OPERATION, identity, cx).await
}

/// 🔄️ Runs one command-less runtime exchange turn over a fresh exchange state, the turn a fixture drives between its own steps.
async fn plugin_exchange_idle<PA: PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, instance_id: u32, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
    let mut state = semio_plugin_runtime_ops::ops_ingress::OriginalCommandExchangeState::empty();
    semio_plugin_runtime_exchange::exch_plugin_exchange::plugin_exchange(runtime, instance_id, &mut None, &mut state, identity, cx).await?;
    Ok(())
}

/// 🏗️ Drives one live instance's metered store constructor through the runtime exchange the reactor uses, so a fixture that
/// loads a document straight after opening the instance finds every store owner catalog installed.
pub async fn plugin_settle_store_constructor<PA: PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, instance_id: u32, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<(),semio_framework_job::OriginalTurnFailure> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while semio_plugin_runtime_ops::ops_document::plugin_store_constructor_pending(runtime, instance_id).await? {
        if std::time::Instant::now() >= deadline { return Err(semio_framework::Fault::from("the instance store constructor did not settle").into()); }
        if cx.should_yield(){return Err(semio_framework::Fault::from("store constructor requires its next original source turn").into())}cx.consume_fuel(1);
        plugin_exchange_idle(runtime, instance_id, identity, cx).await?;
    }
    Ok(())
}

/// 🛬️ [`load_document`] for one instance of a live runtime: the archive comes from the instance's own store stamp and goes
/// through the runtime's archive-load entry points — admit, poll to terminal, acknowledge — the path a checkpoint restore
/// takes.
pub async fn plugin_load_document<PA: PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, instance_id: u32, files: &store::os_store::serialization::ArtifactPackFiles, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<(),semio_framework_job::OriginalTurnFailure> {
    plugin_admit_document_load(runtime, instance_id, files, identity, cx).await?;
    let mut polls = LawDocumentLoadPolls::default();
    let status = loop {
        let status = plugin_poll_document_load(runtime, instance_id, identity, cx).await?;
        let running = law_load_running(&status, &mut polls).map_err(|fault| semio_framework::Fault::from(format!("{} [{}]", fault.message, format!("last process-wide maintenance stage {}, caller stage {}", semio_plugin_reactor_app::LAST_MAINTENANCE_STAGE.load(std::sync::atomic::Ordering::Relaxed), cx.stage()))))?;
        if !running {
            break status;
        }
    };
    semio_plugin_runtime_ops::ops_document::plugin_acknowledge_document_archive_load(runtime, instance_id, LAW_DOCUMENT_LOAD_OPERATION).await?;
    law_load_outcome(status).map_err(Into::into)
}

/// 🛬️ Admits `files` as the whole-document archive load of one instance of a live runtime and returns once the original admission funded its handoff, so a law can step the load itself between its own live maintenance turns.
pub async fn plugin_admit_document_load<PA: PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, instance_id: u32, files: &store::os_store::serialization::ArtifactPackFiles, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<(),semio_framework_job::OriginalTurnFailure> {
    plugin_settle_store_constructor(runtime, instance_id, identity,cx).await?;
    let mut archive = semio_plugin_runtime_ops::ops_document::plugin_document_load_archive(runtime, instance_id, files).await?;
    let mut admission = semio_plugin_runtime_ops::ops_document::OriginalDocumentArchiveAdmission::empty();
    let fresh = OriginalFixtureCaller::turn_fuel();
    let (fresh_grant, _) = cx.original_turn_ceiling();
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(cx, fresh, fresh_grant)?;
        if semio_plugin_runtime_ops::ops_document::plugin_begin_document_archive_load(runtime, instance_id, LAW_DOCUMENT_LOAD_OPERATION, &mut archive, &mut admission, cx).await? { return Ok(()) }
    }
    Err(semio_framework_value::ValueError::invariant("the archive admission exceeded its original caller bound").into())
}

/// 📊️ One exchange turn and one poll of the law document load of [`plugin_admit_document_load`]; the caller judges the status and acknowledges a terminal load.
pub async fn plugin_poll_document_load<PA: PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, instance_id: u32, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<protocol::DocumentArchiveLoadStatus,semio_framework_job::OriginalTurnFailure> {
    let fresh = OriginalFixtureCaller::turn_fuel();
    let (fresh_grant, _) = cx.original_turn_ceiling();
    fixture_renew_turn(cx, fresh, fresh_grant)?;
    cx.consume_fuel(1);
    plugin_exchange_idle(runtime,instance_id,identity,cx).await?;
    let cell=semio_plugin_runtime_ops::ops_wire_limits::runtime_instance_cell(runtime,instance_id)?;
    {let mut instance=cell.host_instance().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"document load maintenance requires its exact available instance"))?;let grant=cx.retained_grant();instance.app.maintenance_step(cx,grant)?;}
    semio_plugin_runtime_ops::ops_document::plugin_poll_document_archive_load(runtime, instance_id, LAW_DOCUMENT_LOAD_OPERATION, &mut bare_identity(),cx).await.map_err(Into::into)
}

/// 📜️ [`plugin_load_document`] for a text pair typed by `S`/`Mutation`: parsed and printed to the pack and SPR the archive
/// load takes, like [`load_document_text`].
pub async fn plugin_load_document_text<PA, S, Mutation>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, instance_id: u32, files: &store::os_store::text_format::ArtifactTextFiles, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<(),semio_framework_job::OriginalTurnFailure>
where
    PA: PluginApp,
    S: Clone + pack::snapshot::ArtifactDsl + pack::snapshot::ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + 'static,
    Mutation: store::OpText + store::OpBinary + store::Mutation<S> + store::ColdMutation<S> + 'static,
{
    let parsed: store::os_store::text_format::ParsedDocumentText<S, Mutation> = store::os_store::text_format::parse_document_text(&files.dsl, &files.ops, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(semio_framework_diagnostic::FaultFrom::into_fault)?;
    let envelope = parsed.into_envelope();
    let pack = store::os_store::text_format::print_document_pack(&envelope).await;
    envelope.retire_unadopted();
    plugin_load_document(runtime, instance_id, &pack.map_err(semio_framework_diagnostic::FaultFrom::into_fault)?, identity,cx).await
}

#[derive(Default)]
struct LawDocumentLoadPolls {
    total: usize,
    last_progress_at: usize,
    completed: u64,
}

/// ⏳️ Whether a polled law load still runs within its no-progress turn limit.
fn law_load_running(status: &protocol::DocumentArchiveLoadStatus, polls: &mut LawDocumentLoadPolls) -> Result<bool, semio_framework::Fault> {
    if !matches!(status.state, protocol::DocumentArchiveLoadState::Pending | protocol::DocumentArchiveLoadState::Running) {
        return Ok(false);
    }
    polls.total += 1;
    if status.completed > polls.completed {
        polls.completed = status.completed;
        polls.last_progress_at = polls.total;
    }
    if polls.total - polls.last_progress_at >= LAW_DOCUMENT_LOAD_MAXIMUM_IDLE_TURNS {
        return Err(semio_framework::Fault::from(format!(
            "the document archive load made no record progress for {LAW_DOCUMENT_LOAD_MAXIMUM_IDLE_TURNS} turns ({} total turns, {:?}, {} of {} records)",
            polls.total, status.state, status.completed, status.total
        )));
    }
    Ok(true)
}

/// 🔁️ The maximum consecutive original law turns without a completed archive record.
const LAW_DOCUMENT_LOAD_MAXIMUM_IDLE_TURNS: usize = 45_000;

/// 🏁️ A law load's acknowledged terminal: `Ready` loaded, `Cancelled` and `Fault` answer a fault (the archive's own on `Fault`).
fn law_load_outcome(status: protocol::DocumentArchiveLoadStatus) -> Result<(), semio_framework::Fault> {
    match status.state {
        protocol::DocumentArchiveLoadState::Ready => Ok(()),
        protocol::DocumentArchiveLoadState::Cancelled => Err(semio_framework::Fault::from("the document archive load was cancelled")),
        _ => Err(semio_framework_diagnostic::decode_fault_bytes(&status.fault)),
    }
}

/// 📜️ [`load_document`] for a text pair: the DSL and op log parse into the envelope whose pack and SPR the archive load
/// takes, through the same printers `document_pack` uses; the parsed envelope is retired through its exact owners, never
/// dropped.
pub async fn load_document_text<A, M>(app: &mut VcsArtifactApp<A, M>, files: &store::os_store::text_format::ArtifactTextFiles, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<(),semio_framework_job::OriginalTurnFailure>
where
    A: ArtifactApp,
    A::Snapshot: pack::snapshot::ArtifactDsl,
    M: store::ReferenceSpaceMember + store::MemberFactory + Send + 'static,
{
    let parsed: store::os_store::text_format::ParsedDocumentText<A::Snapshot, A::Mutation> = store::os_store::text_format::parse_document_text(&files.dsl, &files.ops, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(semio_framework_diagnostic::FaultFrom::into_fault)?;
    let envelope = parsed.into_envelope();
    let pack = store::os_store::text_format::print_document_pack(&envelope).await;
    envelope.retire_unadopted();
    load_document(app, &pack.map_err(semio_framework_diagnostic::FaultFrom::into_fault)?, identity,cx).await
}
/// 🎟️ The fixture's original policy admits each quoted demand without creating new authority.
fn fixture_lifecycle_grant(demand: semio_framework_value::RetirementDemand) -> semio_framework_value::retained_clone::RetainedCloneGrant {
    let grant = fixture_mounted_policy().maintenance;
    assert!(grant.maximum_items > 0 && grant.maximum_copy_bytes >= demand.copy_bytes && grant.maximum_capacity_bytes >= demand.capacity_bytes && grant.maximum_release_bytes >= demand.release_bytes && grant.maximum_depth >= demand.depth, "fixture demand exceeds its original mounted policy");
    grant
}

/// 🌡️ Spends the maintenance the plugin runtime spends on a pressured instance: while a displaced-owner queue of the
/// document or a config-lane store sits at or above `store::os_store::snapshot_read::ARTIFACT_STORE_DISPLACED_PRESSURE_OCCUPANCY`, or a child
/// retirement registry at or above `MAINTENANCE_CHILD_RETIREMENT_PRESSURE_OCCUPANCY`, the runtime drains it in
/// one-item steps of the turn's own retained grant within the same turn. A law that commits faster
/// than the fair rotation retires (a typing run: every keystroke amends one edit and displaces its envelope, snapshot
/// and dag — and a content-addressed child's root and member) calls this after each settled command, as the live host does.
pub fn drain_maintenance_pressure<P: PluginApp>(app: &mut P,cx:&mut semio_framework_job::StepContext<'_>) {
    let mut idle_stages = 0;
    while app.maintenance_under_pressure() {
        let grant = fixture_lifecycle_grant(PluginApp::maintenance_retirement_demands(app, fixture_mounted_policy().maintenance.maximum_copy_bytes,cx.fuel_remaining()).expect("quoted maintenance demand"));
        if cx.should_yield(){return}
        let demand=PluginApp::maintenance_retirement_demands(app,grant.maximum_copy_bytes,cx.fuel_remaining()).expect("original maintenance quote");
        match semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|same,loan|Ok((PluginApp::maintenance_step(app,same,loan)?,PluginApp::maintenance_terminal_is_empty(app)))).expect("original bounded maintenance") {
            semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(progress) if progress != semio_framework_value::retained_clone::RetainedCloneProgress::default() => idle_stages = 0,
            _ => idle_stages += 1,
        }
        assert!(idle_stages <= usize::from(semio_plugin_instance_ladders::ladders_plugin_app_impl::MAINTENANCE_STAGES), "a pressured displaced-owner queue made no maintenance progress over a whole stage rotation");
    }
}

/// 🧪️ Replays `seed_genesis_children`'s roster lookup over a surface's initial document without
/// constructing the app, so a bundle proves at test time what `with_registry_on_bus` would only
/// discover by panicking inside a live guest. The probe snapshot is never dropped: retiring one
/// needs the owner factories a live `ArtifactStore` installs, and this law runs once per surface in
/// a test binary, so it hands the value to `ManuallyDrop` rather than trip the retirement assert.
fn genesis_children_declared<S, M>(snapshot: S, derives: impl Fn(&S, &str, &str) -> Result<bool, semio_framework_value::ValueError>) -> Result<usize, semio_framework::Fault>
where
    S: semio_framework_schema_composition::ArtifactCompositionFields,
    M: store::MemberFactory,
{
    let snapshot = std::mem::ManuallyDrop::new(snapshot);
    let projection = semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(&*snapshot).map_err(|error| semio_plugin_ownership::sdk_fault::plugin_sdk_fault(format!("initial snapshot child projection failed: {error}")))?;
    let mut derived = 0;
    for index in 0..projection.len() {
        let Some((slot, fields)) = projection.get(index) else { break };
        if !derives(&snapshot as &S, slot, fields.child_id).map_err(|error| semio_plugin_ownership::sdk_fault::plugin_sdk_fault(error.into_message()))? {
            continue;
        }
        let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: fields.artifact_kind.to_string(), standard: fields.standard.to_string(), subset: fields.subset.to_string() };
        semio_plugin_instance_children::children_instance_root::genesis_member_schema::<M>(&dialect)?;
        derived += 1;
    }
    Ok(derived)
}

/// ✏️🌱️ Proves this editor's OWN roster (`E::Members`) declares every dialect its initial document
/// derives a genesis child for, and answers how many it checked — a caller pins that count so a
/// surface that stops deriving its children cannot turn the assertion vacuous. Any bundle
/// registering `E` instantiates that same roster, so one assertion covers every bundle.
pub fn assert_editor_genesis_children_declared<E: semio_plugin_decl_surface::ArtifactEditor>() -> Result<usize, semio_framework::Fault> {
    genesis_children_declared::<E::Snapshot, E::Members>(E::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births"), |snapshot, slot, child_id| E::genesis_child_pack(snapshot, slot, child_id).map(|value| value.is_some()))
}

/// 👁️🌱️ Viewer twin of `assert_editor_genesis_children_declared`.
pub fn assert_viewer_genesis_children_declared<V: semio_plugin_decl_surface::ArtifactViewer>() -> Result<usize, semio_framework::Fault> {
    genesis_children_declared::<V::Snapshot, V::Members>(V::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births"), |snapshot, slot, child_id| V::genesis_child_pack(snapshot, slot, child_id).map(|value| value.is_some()))
}

    /// 🎟️ Admits one typed fixture command through the actual typed ingress (`drive_typed`) under its persistent original caller, renewing every turn like the host, and pays the admission source's close before answering the mounted operation's receipt.
    pub async fn dispatch_original_fixture_command<A,M>(app:&mut VcsArtifactApp<A,M>,command:&A::Command,meta:&ActionMeta,mounted_policy:semio_plugin_mounted_owner::MountedOwnerPolicyV1,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework::kernel::InvocationResult,semio_framework_job::OriginalTurnFailure>
    where A:ArtifactApp,M:store::ReferenceSpaceMember+store::MemberFactory+Send+'static{
        semio_framework_job::testkit::issue_initiating_event(cx,OriginalFixtureCaller::event_stock())?;
        let (fresh_fuel,fresh_grant)=(OriginalFixtureCaller::turn_fuel(),cx.original_turn_ceiling().0);
        ensure_fixture_cancellation_issuer(app,cx)?;
        let wire=protocol::OpBinary::encode_op(command).map_err(|_|semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"fixture typed command has no exact wire"))?;
        let mut owned=Some(Box::new(<A::Command as protocol::OpBinary>::decode_op(&wire).map_err(|_|semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"fixture typed command wire does not decode"))?));
        let mut source=semio_plugin_instance_app::OriginalTypedCommand::<A>::default();
        let mut metadata=Some(meta.clone());
        let mut admitted=None;let mut refused=None;
        for _ in 0..OriginalFixtureCaller::maximum_turns(){
            if let Err(failure)=fixture_renew_turn(cx,fresh_fuel,fresh_grant){refused=Some(failure.into());break}
            semio_framework_job::testkit::renew_payload_page_grant(cx);
            let ingress_before=cx.retained_progress();let ingress_turn=std::time::Instant::now();
            let driven=cx.with_retained_loan(mounted_policy.preparation,|same|{admitted=semio_framework_async::poll::resolve_ready(app.drive_typed(&mut source,&mut owned,&mut metadata,identity,same))?;Ok(())});
            if std::env::var_os("SEMIO_COMMAND_COST_TRACE").is_some(){let after=cx.retained_progress();eprintln!("INGRESS-TURN {:>7} B {:>5} i {:>6} us gate {}",after.copied_bytes.saturating_sub(ingress_before.copied_bytes),after.copied_items.saturating_sub(ingress_before.copied_items),ingress_turn.elapsed().as_micros(),semio_framework_job::StepLedger::silent_gate_text().chars().take(200).collect::<String>());}
            if let Err(failure)=driven{refused=Some(failure);break}
            if admitted.is_some(){break}
            if let Err(failure)=app.maintenance_step(cx,mounted_policy.maintenance){refused=Some(failure.into());break}
        }
        let stalled=admitted.is_none().then(||format!("original typed fixture dispatch exceeded its authored turn bound: fuel {}, deadline exceeded {}, cancelled {}, {}",cx.fuel_remaining(),cx.deadline_exceeded(),cx.is_cancelled(),app.typed_operation_diagnostic()));
        for _ in 0..OriginalFixtureCaller::maximum_turns(){
            if !source.pending(){break}
            let quote=source.close_demands()?;let floor=mounted_policy.close;
            let grant=RetainedCloneGrant{maximum_items:floor.maximum_items.max(source.close_items()),maximum_copy_bytes:floor.maximum_copy_bytes.max(quote.copy_bytes),maximum_capacity_bytes:floor.maximum_capacity_bytes.max(quote.capacity_bytes),maximum_release_bytes:floor.maximum_release_bytes.max(quote.release_bytes),maximum_depth:floor.maximum_depth.max(quote.depth)};
            fixture_renew_turn(cx,fresh_fuel,fresh_grant)?;
            cx.settle_receiving_scope()?;
            if let Err(failure)=cx.with_retained_loan(grant,|same|same.with_original_retirement(|same|source.close_step(same)).map(|_|())){return Err(refused.unwrap_or(failure))}
        }
        if let Some(failure)=refused{return Err(failure)}
        admitted.ok_or_else(||semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::WorkLimit,stalled.expect("pending typed fixture dispatch recorded its original turn")).into())
    }

    /// 🧳️ A fixture job retains one original consuming decoder on one finite original work fixture and closes it, with its Source, when it drops.
    pub struct FixtureOriginalJob {
        work: Option<OriginalWorkFixture>,
    }
    impl FixtureOriginalJob {
        /// 🎟️ Admits the original Source of the turn's operation, generation, deadline and fuel over the work fixture's finite stock.
        pub fn new(turn: semio_framework::kernel::RetainedTurnInput) -> Self {
            Self { work: Some(OriginalWorkFixture::with_source(semio_framework_job::OperationId(turn.operation), semio_framework_job::Generation(turn.generation), OriginalWorkFixture::stock(), semio_framework_job::default_now_us, turn.work.absolute_deadline_us, turn.work.fuel)) }
        }
        /// 🛬️ Loans original receiving to a synchronous semantic unit through its real context recipient, renewing turns until the Source has funded its return table.
        pub fn receive<T>(&mut self, grant: RetainedCloneGrant, operation: impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> T) -> T {
            let work = self.work.as_mut().expect("fixture original job retains its work fixture until closed");
            let mut operation = Some(operation);
            let mut stepped = None;
            for _ in 0..OriginalFixtureCaller::maximum_turns() {
                let ran = work.turn(grant, |cx| {
                    let mut scope = None;
                    let ran = cx.with_native_receiving(&mut scope, |receiving, _| { stepped = operation.take().map(|operation| operation(receiving)); Ok(()) })?;
                    if let Some(scope) = scope.filter(|scope| scope.source_refusal.is_some() || scope.call.is_err()) { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "fixture original receiving scope refused").with_retained_progress(scope.retained_progress()).into()) }
                    Ok(ran)
                }).expect("fixture original receiving loan");
                if ran { break }
            }
            stepped.expect("fixture original receiving was not funded within its caller bound")
        }
        /// ♻️ Pays every original receiving retirement action and the Source's own closure from the work fixture's stock.
        pub fn close(&mut self) {
            if let Some(work) = self.work.take() { work.finish() }
        }
    }
    impl Drop for FixtureOriginalJob {
        fn drop(&mut self) { if !std::thread::panicking() { self.close(); } }
    }
#[cfg(test)]
mod renew_turn_laws {
    use super::*;

    /// ⚖️ LAW: every renewed turn starts with the full original fuel and the same retained ceiling over the one long-lived source, so more turns than one context's fuel run and the source still retires.
    #[test]
    fn a_renewed_turn_restores_fuel_and_retained_ceiling_on_the_one_source() {
        let mut scope = OriginalFixtureScope::admit();
        let cx = scope.cx();
        let fresh = cx.fuel_remaining();
        let grant = cx.retained_grant();
        for _ in 0..4 {
            fixture_renew_turn(cx, fresh, grant).expect("the fixture source renews");
            assert_eq!(cx.fuel_remaining(), fresh);
            assert_eq!(cx.retained_grant(), grant);
            cx.consume_fuel(fresh - 1);
            cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, ..Default::default() }).expect("the renewed ceiling admits one item");
        }
        assert_eq!(cx.fuel_remaining(), 1);
        fixture_renew_turn(cx, fresh, grant).expect("the last turn renews so the scope retires from fresh fuel");
    }

    /// 🏔️ Restores an issued turn after its predecessor has no available admission items.
    #[test]
    fn archive_admission_uses_the_issued_turn_after_a_local_grant_is_spent() {
        let mut scope = OriginalFixtureScope::admit();
        let cx = scope.cx();
        let source = cx.original_recipient_identity();
        let fuel = OriginalFixtureCaller::turn_fuel();
        let (issued, _) = cx.original_turn_ceiling();
        fixture_renew_turn(cx, fuel, RetainedCloneGrant { maximum_items: 1, ..issued }).expect("narrow original fixture turn");
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, ..Default::default() }).expect("consume the last item of this turn");
        assert_eq!(cx.retained_grant().maximum_items, 0);
        fixture_renew_turn(cx, fuel, issued).expect("renew the issued archive turn");
        assert!(cx.retained_grant().maximum_items >= 2);
        assert_eq!(cx.original_recipient_identity(), source);
    }

    /// 📨️ An unused original action input retires after the action spent the last item of its turn.
    #[test]
    fn unused_action_inputs_retire_after_a_spent_dispatch_turn() {
        let mut scope = OriginalFixtureScope::admit();
        let cx = scope.cx();
        let (issued, _) = cx.original_turn_ceiling();
        let source = cx.original_recipient_identity();
        fixture_renew_turn(cx,OriginalFixtureCaller::turn_fuel(),RetainedCloneGrant { maximum_items: 1, ..issued }).unwrap();
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, ..Default::default() }).unwrap();
        assert_eq!(cx.retained_grant().maximum_items, 0);

        close_fixture_action_inputs(Some(semio_framework_value::DslValue::String("unused".into())),None,cx,fixture_mounted_policy().close);

        assert_eq!(cx.original_recipient_identity(), source);
    }

    /// ⚖️ A load that never advances stops with a fault at the authored idle bound.
    #[test]
    fn a_load_that_never_completes_stops_at_the_turn_bound() {
        let status = protocol::DocumentArchiveLoadStatus { operation: 0, state: protocol::DocumentArchiveLoadState::Running, completed: 0, total: 0, ahead: 0, fault: Vec::new() };
        let mut polls = LawDocumentLoadPolls::default();
        let mut turns = 0usize;
        let outcome = loop {
            turns += 1;
            match law_load_running(&status, &mut polls) {
                Ok(true) => continue,
                other => break other,
            }
        };
        assert!(outcome.is_err());
        assert_eq!(turns, LAW_DOCUMENT_LOAD_MAXIMUM_IDLE_TURNS);
    }

    /// 📈️ A large load can advance beyond the original idle window without changing its turn grant.
    #[test]
    fn advancing_archive_records_renew_the_idle_window() {
        let mut status = protocol::DocumentArchiveLoadStatus { operation: 0, state: protocol::DocumentArchiveLoadState::Running, completed: 12_687, total: 12_692, ahead: 0, fault: Vec::new() };
        let mut polls = LawDocumentLoadPolls { total: LAW_DOCUMENT_LOAD_MAXIMUM_IDLE_TURNS - 1, last_progress_at: 0, completed: 12_686 };
        assert!(law_load_running(&status, &mut polls).unwrap());
        assert_eq!(polls.total, LAW_DOCUMENT_LOAD_MAXIMUM_IDLE_TURNS);
        assert!(law_load_running(&status, &mut polls).unwrap());
        status.state = protocol::DocumentArchiveLoadState::Ready;
        status.completed = status.total;
        assert!(!law_load_running(&status, &mut polls).unwrap());
    }
}

/// 🗝️ One original fixture scope with its keyed cancellation issuer admitted, so a test begins, cleans and closes keyed leases through genuine original turns.
pub struct KeyedCancellationFixture {
    pub scope: OriginalFixtureScope,
    pub issuer: semio_plugin_operation::ToolCancellationIssuer,
}
impl KeyedCancellationFixture {
    pub fn open() -> Self {
        let mut value = Self { scope: OriginalFixtureScope::admit(), issuer: semio_plugin_operation::ToolCancellationIssuer::empty() };
        for _ in 0..100_000 {
            if value.issuer.ready() { return value; }
            let cx = value.scope.cx();
            let parent = cx.original_source_parent().unwrap();
            value.issuer.admit_step(parent, cx).unwrap();
        }
        panic!("original keyed fixture issuer admission stalled")
    }
    pub fn begin(&mut self, key: semio_plugin_operation::ToolOperationKey) -> semio_plugin_operation::ToolCancellationLease {
        for _ in 0..100_000 {
            if let Some(lease) = self.issuer.begin(&key, self.scope.cx()).unwrap() { return lease; }
        }
        panic!("original fixture lease admission stalled")
    }
    pub fn begin_keyed(&mut self, key: semio_plugin_operation::ToolOperationKey) -> semio_plugin_operation::ToolCancellationLease {
        for _ in 0..100_000 {
            if let Some(lease) = self.issuer.begin_keyed(&key, self.scope.cx()).unwrap() { return lease; }
        }
        panic!("original keyed fixture lease admission stalled")
    }
    pub fn handle(&self) -> &semio_plugin_operation::ToolCancellationHandle { self.issuer.handle().unwrap() }
    pub fn cleanup(&mut self, index: usize, finished_only: bool) -> bool {
        for _ in 0..100_000 {
            if self.issuer.cleanup_slot(index, self.scope.cx(), finished_only).unwrap() { return true; }
        }
        panic!("original keyed cancellation slot cleanup stalled")
    }
    pub fn close_lease(&mut self, lease: semio_plugin_operation::ToolCancellationLease) {
        let mut original = Some(lease);
        let mut cursor = None;
        for _ in 0..100_000 {
            if original.is_none() { break; }
            let cx = self.scope.cx();
            let (owner, progress) = semio_plugin_operation::original_lease_cursor_admit(&mut original, cx.retained_grant()).unwrap();
            cursor = owner;
            cx.consume_retained(progress).unwrap();
            if progress.copied_items > 0 { cx.consume_fuel(1); }
        }
        assert!(original.is_none());
        let mut cursor = Some(cursor.expect("original lease cursor admitted"));
        for _ in 0..100_000 {
            let cx = self.scope.cx();
            let handle = self.issuer.handle().unwrap();
            let grant = cx.retained_grant();
            if cursor.as_ref().unwrap().terminal_is_empty() {
                let progress = semio_plugin_operation::original_lease_cursor_release(&mut cursor, grant).unwrap();
                cx.consume_retained(progress).unwrap();
                if progress.copied_items > 0 { cx.consume_fuel(1); }
            } else if let Some((poll, performed)) = cx.with_original_effect(grant, |_, effect| cursor.as_mut().unwrap().close_step(handle, effect)).unwrap() {
                cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
                let semio_framework_value::RetainedWorkPoll::Complete(turn) = poll else { panic!("original keyed fixture lease close stayed pending") };
                turn.result.unwrap();
            }
            if cursor.is_none() { return; }
        }
        panic!("original keyed fixture lease closure stalled")
    }
    pub fn close(mut self) {
        for _ in 0..100_000 {
            if self.issuer.terminal_is_empty() { self.scope.retire(); return; }
            let cx = self.scope.cx();
            let parent = cx.original_source_parent().unwrap();
            self.issuer.close_step(parent, cx).unwrap();
        }
        panic!("original keyed fixture issuer closure stalled")
    }
}

