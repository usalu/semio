//! 🪜️ Runs pressure units first, then visits live owners in round-robin order. The close ladder shares the ingress, store-replacement, and archive-load units.
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_instance_extension::InstanceExtension;
use semio_plugin_reactor_app::LAST_MAINTENANCE_STAGE;
use store::{MemberFactory, ReferenceSpaceMember};
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use crate::LifecycleCtx;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use semio_plugin_instance_ladders::ladders_plugin_app_impl::MAINTENANCE_STAGES;
use semio_plugin_instance_ladders::{ladder_visits_position,ArchiveGate, ArchiveStallObservation, DOCUMENT_ARCHIVE_WAIT_CEILING_US, MAINTENANCE_POSITIONS, MaintenanceUnit, archive_gate, archive_starved_cause, archive_wait_cause};

/// 🧮️ What a turn that ended on one unit's progress does to the archive wait witness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArchiveWaitEffect{Clear,Observe,Keep}

/// 🧮️ Only progress of the archive or replacement unit itself clears the wait; progress of any other unit (a busy mounted job, say) leaves it counting when this turn already saw the funded phase wait, and otherwise leaves it alone.
fn archive_wait_effect(unit_is_archive:bool,archive_waited:bool)->ArchiveWaitEffect{
    if unit_is_archive{ArchiveWaitEffect::Clear}else if archive_waited{ArchiveWaitEffect::Observe}else{ArchiveWaitEffect::Keep}
}

#[cfg(test)]
mod archive_wait_effect_laws{
    use super::*;
    #[test]
    fn a_busy_unrelated_stage_never_resets_a_waiting_archive_but_its_own_progress_does(){
        assert_eq!(archive_wait_effect(false,true),ArchiveWaitEffect::Observe);
        assert_eq!(archive_wait_effect(false,false),ArchiveWaitEffect::Keep);
        assert_eq!(archive_wait_effect(true,false),ArchiveWaitEffect::Clear);
        assert_eq!(archive_wait_effect(true,true),ArchiveWaitEffect::Clear);
    }
}

/// 🏷️ A ladder pass labels its own stages and hands the turn's label back, so work after maintenance is never attributed to it.
fn restore_stage(cx:&mut semio_framework_job::StepContext<'_>,prior:&'static str){if cx.stage()!=prior{cx.set_stage(prior);}}

fn empty_demand()->semio_framework_value::RetirementDemand{Default::default()}

const TRAIL_CAPACITY: usize = 64;

/// 🧭️ A ladder decision retained until the stall diagnostic needs its text.
enum TrailEntry {
    Pass { fuel: u64, yielded: bool, items: usize },
    Starved(u64),
    Deferred(u64),
    Unfunded(u64, &'static str),
    Stepped(u64, &'static str),
}

thread_local! {
    static LADDER_TRAIL: std::cell::RefCell<std::collections::VecDeque<TrailEntry>> =
        const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
}

/// 🧮️ Retains one decision in the bounded ring, dropping the oldest after a wrap.
fn trail(entry: TrailEntry) {
    LADDER_TRAIL.with(|ring| {
        let mut ring = ring.borrow_mut();
        if ring.len() == TRAIL_CAPACITY {
            ring.pop_front();
        }
        ring.push_back(entry);
    });
}

/// 📝️ Renders the last ladder decisions, oldest first, when reporting a stall.
fn trail_text() -> String {
    use std::fmt::Write as _;

    LADDER_TRAIL.with(|ring| {
        let ring = ring.borrow();
        let mut text = String::new();
        for (index, entry) in ring.iter().enumerate() {
            if index != 0 {
                text.push(' ');
            }
            match entry {
                TrailEntry::Pass { fuel, yielded, items } => write!(text, "L f={fuel} y={yielded} i={items}"),
                TrailEntry::Starved(unit) => write!(text, "{unit}S"),
                TrailEntry::Deferred(unit) => write!(text, "{unit}D"),
                TrailEntry::Unfunded(unit, resource) => write!(text, "{unit}U{resource}"),
                TrailEntry::Stepped(unit, result) => write!(text, "{unit}{result}"),
            }
            .expect("formatting into a string cannot fail");
        }
        text
    })
}

#[cfg(test)]
#[test]
fn archive_stall_trail_matches_the_fixture() {
    LADDER_TRAIL.with(|ring| ring.borrow_mut().clear());
    for line in include_str!("🧪️tests/🧫️fixtures/trail.tsv").lines() {
        let mut columns = line.split('\t');
        let kind = columns.next().expect("trail row");
        let mut next = || columns.next().expect("trail field");
        match kind {
            "pass" => trail(TrailEntry::Pass {
                fuel: next().parse().expect("fuel"),
                yielded: next().parse().expect("yielded"),
                items: next().parse().expect("items"),
            }),
            "starved" => trail(TrailEntry::Starved(next().parse().expect("unit"))),
            "deferred" => trail(TrailEntry::Deferred(next().parse().expect("unit"))),
            "unfunded" => trail(TrailEntry::Unfunded(next().parse().expect("unit"), next())),
            "stepped" => trail(TrailEntry::Stepped(next().parse().expect("unit"), next())),
            "repeat-deferred" => {
                let count: usize = next().parse().expect("count");
                let unit = next().parse().expect("unit");
                for _ in 0..count {
                    trail(TrailEntry::Deferred(unit));
                }
            }
            "reset" => LADDER_TRAIL.with(|ring| ring.borrow_mut().clear()),
            "expect" => assert_eq!(trail_text(), columns.next().unwrap_or_default()),
            other => panic!("unexpected trail fixture row {other}"),
        }
    }
}

/// 🧭️ One letter naming how a unit step ended.
fn step_letter(step:&PluginLifecycleStep)->&'static str{match step{PluginLifecycleStep::Progress(progress)if *progress==RetainedCloneProgress::default()=>"e",PluginLifecycleStep::Progress(_)=>"p",PluginLifecycleStep::Complete(_)=>"c",PluginLifecycleStep::AwaitingInput{..}=>"w",PluginLifecycleStep::Blocked{..}=>"b"}}

/// 🚄️ How many load units run before the ladder is walked again, so that no other unit starves.
const LOAD_UNIT_REPEATS: usize = 64;

/// ⏱️ The time one maintenance pass of a running load takes: input, cancel and polls are served between turns, and the
/// wrappers around a turn are paid once for all of its units.
const LOAD_PASS_SLICE_US: u64 = 24_000;

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X: InstanceExtension> LifecycleCtx<'_, A, M, X> {
    /// 🎡️ Visits units in fair order and spends the grant on the first one that releases something. An empty or unfunded
    /// unit never consumes the call; a blocked or input-starved unit is remembered and reported only when nothing else moved.
    pub fn maintenance_ladder_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,loan:RetainedCloneGrant)->Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        let prior=cx.stage();
        let step=self.maintenance_ladder_passes(cx,loan);
        restore_stage(cx,prior);
        step
    }

    fn maintenance_ladder_passes(&mut self,cx:&mut semio_framework_job::StepContext<'_>,loan:RetainedCloneGrant)->Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        use semio_plugin_ownership::bounded_ownership::original_lifecycle_delta;
        let empty = RetainedCloneProgress::default();
        let before = cx.retained_progress();
        let reserved_before = cx.reserved_return_progress();
        let mut spent = empty;
        if self.shared().ladder_ref().maintenance_ladder_idle() {
            self.maintenance.archive_stall.clear();
            return Ok(PluginLifecycleStep::Complete(empty));
        }
        let started = cx.now_us();
        let pass_us = if self.shared().ladder_ref().document_archive_load_is_live() { LOAD_PASS_SLICE_US } else { semio_plugin_instance_ladders::MAINTENANCE_PASS_SLICE_US };
        let slice = semio_framework_trace::scaled_step_budget_us(pass_us, cx.deadline_us().saturating_sub(started.unwrap_or_default()));
        let mut load: Option<(u8, usize)> = None;
        loop {
            let reserved = original_lifecycle_delta(reserved_before, cx.reserved_return_progress())?;
            let fresh = original_lifecycle_delta(reserved, spent)?;
            let remaining = semio_plugin_reactor_app::remaining_plugin_turn_grant(loan, fresh);
            if cx.should_yield() || remaining.maximum_items == 0 {
                let pending = spent == empty && self.document_archive_pending(cx, loan)?;
                self.archive_stall_exit(cx, pending, remaining.maximum_items == 0);
                return Ok(PluginLifecycleStep::Progress(spent));
            }
            trail(TrailEntry::Pass { fuel: cx.fuel_remaining(), yielded: cx.should_yield(), items: remaining.maximum_items });
            let mut repeated = None;
            if let Some((stage, left)) = load.filter(|(_, left)| *left > 0) {
                for stage in [stage, if stage == 24 { 14 } else { 24 }] {
                    if let Some(step) = self.maintenance_load_unit_repeat(MaintenanceUnit::Stage(stage), cx, remaining)? {
                        repeated = Some(step);
                        load = Some((stage, left - 1));
                        break;
                    }
                }
            }
            let step = match repeated {
                Some(step) => step,
                None => {
                    let step = self.maintenance_ladder_unit_step(cx, remaining)?;
                    semio_plugin_instance_ladders::record_maintenance_walk(!matches!(step, PluginLifecycleStep::Progress(progress) if progress.copied_items != 0));
                    load = match LAST_MAINTENANCE_STAGE.load(std::sync::atomic::Ordering::Relaxed) {
                        stage @ (14 | 24) => Some((stage as u8, LOAD_UNIT_REPEATS)),
                        _ => None,
                    };
                    step
                }
            };
            if matches!(step, PluginLifecycleStep::Progress(progress) if progress.copied_items != 0) {
                semio_plugin_instance_ladders::record_maintenance_unit();
                semio_plugin_instance_ladders::record_maintenance_stage(LAST_MAINTENANCE_STAGE.load(std::sync::atomic::Ordering::Relaxed));
            }
            spent = original_lifecycle_delta(before, cx.retained_progress())?;
            if !matches!(step, PluginLifecycleStep::Progress(progress) if progress.copied_items != 0) {
                return Ok(if spent == empty { step } else { PluginLifecycleStep::Progress(spent) });
            }
            if !semio_plugin_instance_ladders::maintenance_pass_open(spent.copied_items, started.zip(cx.now_us()).map(|(start, now)| now.saturating_sub(start)), slice) {
                return Ok(PluginLifecycleStep::Progress(spent));
            }
        }
    }

    /// 🚄️ Steps the load unit `unit` again without walking the ladder, as long as it advances: a load takes hundreds of
    /// thousands of units, and a walk quotes every stage for each. `None` when the unit has nothing funded to do, so the
    /// next step walks the ladder.
    fn maintenance_load_unit_repeat(&mut self,unit:MaintenanceUnit,cx:&mut semio_framework_job::StepContext<'_>,loan:RetainedCloneGrant)->Result<Option<PluginLifecycleStep>,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        let live=cx.retained_grant();
        let remaining=live.restricted_by(loan);
        let grant=RetainedCloneGrant{maximum_items:remaining.maximum_items.min(1),..remaining};
        if grant.maximum_items==0{return Ok(None)}
        let Some(demand)=self.shared().ladder_ref().maintenance_unit_demand(unit,grant.maximum_copy_bytes,cx.fuel_remaining())?.filter(|demand|*demand!=empty_demand())else{return Ok(None)};
        let (loan,grant)=if semio_plugin_ownership::bounded_ownership::plugin_grant_funds(demand,grant){(loan,grant)}else{let widened=semio_plugin_mounted_owner::covering_grant(loan,demand,live);(widened,RetainedCloneGrant{maximum_items:grant.maximum_items,..live.restricted_by(widened)})};
        if semio_plugin_ownership::bounded_ownership::plugin_grant_shortfall(demand,grant).is_some(){return Ok(None)}
        let step=self.ladder_ctx().maintenance_unit_step(unit,cx,loan)?;
        Ok(matches!(step,PluginLifecycleStep::Progress(progress) if progress.copied_items!=0).then_some(step))
    }

    /// 🛡️ Whether a whole-document archive phase is quoted and not yet terminal, so a turn that ends without its progress is a stalled turn.
    fn document_archive_pending(&self,cx:&semio_framework_job::StepContext<'_>,loan:RetainedCloneGrant)->Result<bool,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        Ok(self.shared().ladder_ref().maintenance_unit_demand(MaintenanceUnit::Stage(24),loan.maximum_copy_bytes,cx.fuel_remaining())?.is_some_and(|demand|demand!=empty_demand()))
    }

    /// 🛡️ Every early exit of a ladder pass runs through here: it marks the maintenance starved and, while a load is pending, names the starved axis (`items`, `turn fuel` or `turn time`) and arms the stall ceiling instead of returning silently.
    fn archive_stall_exit(&mut self,cx:&mut semio_framework_job::StepContext<'_>,pending:bool,items_exhausted:bool){
        semio_plugin_reactor_app::maintenance_starved_mark();
        if !pending{return}
        self.maintenance.archive_stall.starve(if items_exhausted{"items"}else if cx.fuel_exhausted(){"turn fuel"}else{"turn time"});
        self.observe_archive_wait(cx);
    }

    /// ⏳️ Counts one more turn the pending archive load made no progress, whichever unit finished the turn: progress of an unrelated stage never resets the wait, so the load ceiling still fires. Past each ten seconds it prints the live load diagnostic when runtime diagnostics are on.
    fn observe_archive_wait(&mut self,cx:&mut semio_framework_job::StepContext<'_>){
        let seen=self.maintenance.archive_stall.observe(cx.now_us());
        static REPORTED_TEN_SECONDS:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
        let tens=seen.waited_us/10_000_000;
        if semio_framework_trace::runtime_diagnostics_enabled()&&REPORTED_TEN_SECONDS.swap(tens,std::sync::atomic::Ordering::Relaxed)!=tens&&tens!=0{
            eprintln!("[TRACE] document load stalled {}us: stage={} work={}/{} decoder_ready={} {}", seen.waited_us, cx.stage(), cx.fuel_remaining(), cx.original_turn_ceiling().1, cx.native_receiving_identity().is_some(), self.shared().ladder_ref().document_load_diagnostic(cx.retained_grant()));
        }
        self.expire_archive_stall(cx,seen);
    }

    /// 🛑️ Ends every live load as a typed `plugin.document-load.failed` fault once the stall reached its ceiling, once per fault: a load that already carries its fault or cancel is not live, so a later observation neither formats the diagnostic nor raises it again. The cause names the starved axis, or else the owner the funded phase waits on, and says when the stall is guest-internal.
    pub fn expire_archive_stall(&mut self,cx:&semio_framework_job::StepContext<'_>,seen:ArchiveStallObservation){
        if !seen.expired||!self.shared().ladder_ref().document_archive_load_is_live(){return}
        let grant=cx.retained_grant();
        let axis=seen.axis.or_else(||{
            if grant.maximum_items<semio_plugin_instance_ladders::DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS{return Some("items")}
            let demand=self.shared().ladder_ref().document_archive_demands(false,grant.maximum_copy_bytes).ok()?;
            semio_plugin_ownership::bounded_ownership::plugin_grant_shortfall(demand,grant).map(|(resource,_,_)|resource)
        });
        let diagnostic=format!("{} {} fuel={} deadline_exceeded={} trail=[{}]",self.shared().ladder_ref().document_load_diagnostic(grant),semio_framework_job::StepLedger::silent_gate_text(),cx.fuel_remaining(),cx.deadline_exceeded(),trail_text());
        let cause=match axis{
            Some(axis)=>archive_starved_cause(axis),
            None=>archive_wait_cause(self.shared().ladder_ref().document_archive_wait_owner()).to_owned(),
        };
        self.ladder_ctx().expire_stalled_document_archive_loads(seen.waited_us,DOCUMENT_ARCHIVE_WAIT_CEILING_US,&format!("{cause} [{diagnostic}]"));
    }

    fn maintenance_ladder_unit_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,loan:RetainedCloneGrant)->Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        if semio_framework_trace::runtime_diagnostics_enabled() && self.shared().ladder_ref().has_document_archive_trace_owner() {
            static ARCHIVE_REPORTED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(u64::MAX);
            if let Some(tick) = cx.now_us().map(|now| now / 10_000_000) {
                if ARCHIVE_REPORTED.swap(tick, std::sync::atomic::Ordering::Relaxed) != tick {
                    self.shared().ladder_ref().trace_document_load_owners();
                }
            }
        }
        LAST_MAINTENANCE_STAGE.store(u64::MAX,std::sync::atomic::Ordering::Relaxed);let empty=RetainedCloneProgress::default();let cursor=self.maintenance.maintenance_stage;let mut awaiting=None;let mut blocked=None;let mut archive_waited=false;self.maintenance.archive_stall.begin_pass();let archive_pending=self.document_archive_pending(cx,loan)?;let skip_fixed=std::mem::take(&mut self.maintenance.fixed_unit_won_last_pass);
        let live=cx.retained_grant();
        let remaining=live.restricted_by(loan);
        let grant=RetainedCloneGrant { maximum_items: remaining.maximum_items.min(1), ..remaining };
        for position in 0..MAINTENANCE_POSITIONS{
            if !ladder_visits_position(skip_fixed,position){continue}
            if cx.should_yield(){self.archive_stall_exit(cx,archive_pending,false);return Ok(PluginLifecycleStep::Progress(empty))}
            if grant.maximum_items==0{self.archive_stall_exit(cx,archive_pending,true);return Ok(PluginLifecycleStep::Progress(empty))}
            let Some(unit)=self.shared().ladder_ref().maintenance_unit_at(position,cursor)else{if position!=0{cx.consume_fuel(1);}continue};
            let archive=matches!(unit,MaintenanceUnit::Stage(24));
            let available_items=remaining.maximum_items;
            if archive_pending{
                let archive_dependency = matches!(unit, MaintenanceUnit::Stage(8 | 14 | 15) | MaintenanceUnit::Pressure(8));
                match archive_gate(true,archive,archive_dependency,available_items){
                    ArchiveGate::Run=>{}
                    ArchiveGate::Starved=>{trail(TrailEntry::Starved(unit.trace()));semio_plugin_reactor_app::maintenance_starved_mark();self.maintenance.archive_stall.starve("items");archive_waited=true;cx.consume_fuel(1);continue}
                    ArchiveGate::Deferred=>{trail(TrailEntry::Deferred(unit.trace()));semio_plugin_reactor_app::maintenance_starved_mark();cx.consume_fuel(1);continue}
                }
            }
            if matches!(unit,MaintenanceUnit::Stage(14)|MaintenanceUnit::Pressure(14)){cx.set_stage("maintenance.store-replacement.quote");}
            let Some(demand)=self.shared().ladder_ref().maintenance_unit_demand(unit,grant.maximum_copy_bytes,cx.fuel_remaining())?else{cx.consume_fuel(1);continue};
            let (loan,grant)=if semio_plugin_ownership::bounded_ownership::plugin_grant_funds(demand,grant){(loan,grant)}else{let widened=semio_plugin_mounted_owner::covering_grant(loan,demand,live);(widened,RetainedCloneGrant{maximum_items:grant.maximum_items,..live.restricted_by(widened)})};
            if let Some((resource,_,_))=semio_plugin_ownership::bounded_ownership::plugin_grant_shortfall(demand,grant){trail(TrailEntry::Unfunded(unit.trace(), resource));semio_plugin_reactor_app::maintenance_starved_mark();if matches!(unit,MaintenanceUnit::Stage(14|24)|MaintenanceUnit::Pressure(14|24)){self.maintenance.archive_stall.starve(resource);archive_waited=true;if resource=="depth"{self.ladder_ctx().strand_document_archive_loads(resource,demand.depth,grant.maximum_depth)}}cx.consume_fuel(1);continue}
            if matches!(unit,MaintenanceUnit::MediaRefusal)&&self.media.quoted_media_refusal_selected(){return self.ladder_ctx().maintenance_unit_step(unit,cx,grant)}
            if matches!(unit,MaintenanceUnit::Stage(14)|MaintenanceUnit::Pressure(14)){cx.set_stage("maintenance.store-replacement.step");}
            let step=if matches!(unit,MaintenanceUnit::ToolOverlay)&&self.tools.original_tool_follow.is_some(){
                LAST_MAINTENANCE_STAGE.store(unit.trace(),std::sync::atomic::Ordering::Relaxed);
                self.ladder_ctx().maintenance_unit_step(unit,cx,loan)?
            }else if let MaintenanceUnit::Stage(stage @ (0 | 7 | 14 | 24))=unit{
                self.maintenance.maintenance_stage=(stage+1)%MAINTENANCE_STAGES;
                LAST_MAINTENANCE_STAGE.store(unit.trace(),std::sync::atomic::Ordering::Relaxed);
                self.ladder_ctx().maintenance_unit_step(unit,cx,loan)?
            }else{
                semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|same,actual|{
                    if let MaintenanceUnit::Stage(stage)=unit{self.maintenance.maintenance_stage=(stage+1)%MAINTENANCE_STAGES}LAST_MAINTENANCE_STAGE.store(unit.trace(),std::sync::atomic::Ordering::Relaxed);
                    let step=self.ladder_ctx().maintenance_unit_step(unit,same,actual)?;
                    Ok((step,true))
                })?
            };
            trail(TrailEntry::Stepped(unit.trace(), step_letter(&step)));
            let step=match(unit,step){(MaintenanceUnit::Stage(14|24)|MaintenanceUnit::Pressure(14|24),PluginLifecycleStep::Progress(progress))if progress==empty=>{archive_waited=true;PluginLifecycleStep::AwaitingInput{reason:"funded archive or replacement phase awaits its original host, worker or replacement owner"}},(_,step)=>step};
            match step{PluginLifecycleStep::Progress(progress)|PluginLifecycleStep::Complete(progress)if progress!=empty=>{match archive_wait_effect(matches!(unit,MaintenanceUnit::Stage(8|14|15|24)|MaintenanceUnit::Pressure(8|14|24)),archive_waited){ArchiveWaitEffect::Clear=>self.maintenance.archive_stall.clear(),ArchiveWaitEffect::Observe=>self.observe_archive_wait(cx),ArchiveWaitEffect::Keep=>{}}self.maintenance.fixed_unit_won_last_pass=position<semio_plugin_instance_ladders::FIXED_PRIORITY_POSITIONS;return Ok(PluginLifecycleStep::Progress(progress))},step@PluginLifecycleStep::AwaitingInput{..}=>awaiting=awaiting.or(Some(step)),step@PluginLifecycleStep::Blocked{..}=>blocked=blocked.or(Some(step)),PluginLifecycleStep::Progress(_)|PluginLifecycleStep::Complete(_)=>{}}
        }
        if archive_waited||archive_pending||self.shared().ladder_ref().document_archive_load_is_live() {
            self.observe_archive_wait(cx);
        } else {
            self.maintenance.archive_stall.clear();
        }
        if awaiting.is_none() && self.shared().ladder_ref().document_archive_waits_for_host() {
            awaiting=Some(PluginLifecycleStep::AwaitingInput { reason: "retained archive load awaits original host polling or acknowledgement" });
        }
        Ok(awaiting.or(blocked).unwrap_or_else(||if self.shared().ladder_ref().maintenance_ladder_terminal_is_empty(){PluginLifecycleStep::Complete(empty)}else{PluginLifecycleStep::Progress(empty)}))
    }
}
