//! 🪜️ Runs pressure units first, then visits live owners in round-robin order. The close ladder shares the ingress, store-replacement, and archive-load units.
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use semio_plugin_decl_emission::Emit;
use semio_framework::FaultFrom;
use std::future::Future;
use semio_plugin_instance_extension::InstanceExtension;
use semio_plugin_reactor_app::{LAST_MAINTENANCE_STAGE, PluginApp};
use store::{MemberFactory, Mutation, ReferenceSpaceMember};
use protocol::OpText;
use semio_plugin_ownership::bounded_ownership::{PluginLifecycleStep, plugin_grant_funds};
use crate::VcsArtifactApp;
use semio_ui_contract::*;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use semio_plugin_instance_ladders::ladders_plugin_app_impl::MAINTENANCE_STAGES;
use semio_plugin_instance_ladders::{ArchiveGate, MAINTENANCE_POSITIONS, MaintenanceUnit, archive_gate, archive_wait_ceiling_us, archive_wait_expired};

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

fn empty_demand()->semio_framework_value::RetirementDemand{Default::default()}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static> VcsArtifactApp<A, M> {
    /// 🎡️ Visits units in fair order and spends the grant on the first one that releases something. An empty or unfunded
    /// unit never consumes the call; a blocked or input-starved unit is remembered and reported only when nothing else moved.
    pub(crate) fn maintenance_ladder_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,loan:RetainedCloneGrant)->Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        use semio_plugin_ownership::bounded_ownership::original_lifecycle_delta;
        let empty = RetainedCloneProgress::default();
        let before = cx.retained_progress();
        let reserved_before = cx.reserved_return_progress();
        let mut spent = empty;
        loop {
            let reserved = original_lifecycle_delta(reserved_before, cx.reserved_return_progress())?;
            let fresh = original_lifecycle_delta(reserved, spent)?;
            let remaining = semio_plugin_reactor_app::remaining_plugin_turn_grant(loan, fresh);
            if cx.should_yield() || remaining.maximum_items == 0 { semio_plugin_reactor_app::maintenance_starved_mark(); return Ok(PluginLifecycleStep::Progress(spent)); }
            let step = self.maintenance_ladder_unit_step(cx, remaining)?;
            spent = original_lifecycle_delta(before, cx.retained_progress())?;
            if !matches!(step, PluginLifecycleStep::Progress(progress) if progress.copied_items != 0) {
                return Ok(if spent == empty { step } else { PluginLifecycleStep::Progress(spent) });
            }
        }
    }

    /// ⏳️ Counts one more turn the funded archive or replacement phase waited on its owner, whichever unit finished the turn: progress of an unrelated stage never resets the wait, so the load ceiling still fires. Past each ten seconds it prints the live load diagnostic when runtime diagnostics are on.
    fn observe_archive_wait(&mut self,cx:&mut semio_framework_job::StepContext<'_>){
        let Some(waited_us)=self.maintenance.archive_wait.observe(cx.now_us(),()) else{return};
        static REPORTED_TEN_SECONDS:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
        let tens=waited_us/10_000_000;
        if semio_framework_trace::runtime_diagnostics_enabled()&&REPORTED_TEN_SECONDS.swap(tens,std::sync::atomic::Ordering::Relaxed)!=tens&&tens!=0{
            eprintln!("[TRACE] document load stalled {waited_us}us: stage={} work={}/{} decoder_ready={} {}", cx.stage(), cx.fuel_remaining(), cx.original_turn_ceiling().1, cx.native_receiving_identity().is_some(), self.ladder_ref().document_load_diagnostic(cx.retained_grant()));
        }
        let starved=self.maintenance.archive_starved;
        if archive_wait_expired(waited_us,starved.is_some()){
            let cause=match starved{
                Some(resource)=>format!("its archive unit stayed starved on {resource} and its grant never funded the quoted phase [{}]",self.ladder_ref().document_load_diagnostic(cx.retained_grant())),
                None=>"its host, worker or replacement owner never answered".to_owned(),
            };
            self.ladder_ctx().expire_stalled_document_archive_loads(waited_us,archive_wait_ceiling_us(starved.is_some()),&cause);
        }
    }

    fn maintenance_ladder_unit_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,loan:RetainedCloneGrant)->Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        LAST_MAINTENANCE_STAGE.store(u64::MAX,std::sync::atomic::Ordering::Relaxed);let empty=RetainedCloneProgress::default();let cursor=self.maintenance.maintenance_stage;let mut awaiting=None;let mut blocked=None;let mut archive_waited=false;self.maintenance.archive_starved=None;let archive_pending=self.ladder_ref().maintenance_unit_demand(MaintenanceUnit::Stage(24),loan.maximum_copy_bytes,cx.fuel_remaining())?.is_some_and(|demand|demand!=empty_demand());
        for position in 0..MAINTENANCE_POSITIONS{
            if cx.should_yield(){semio_plugin_reactor_app::maintenance_starved_mark();return Ok(PluginLifecycleStep::Progress(empty))}
            let grant=semio_plugin_ownership::bounded_ownership::original_lifecycle_grant(cx,loan);if grant.maximum_items==0{semio_plugin_reactor_app::maintenance_starved_mark();return Ok(PluginLifecycleStep::Progress(empty))}
            let Some(unit)=self.ladder_ref().maintenance_unit_at(position,cursor)else{if position!=0{cx.consume_fuel(1);}continue};
            let archive=matches!(unit,MaintenanceUnit::Stage(24));
            let available_items=loan.maximum_items.min(cx.retained_grant().maximum_items);
            if archive_pending{
                let archive_dependency = matches!(unit, MaintenanceUnit::Stage(8 | 14 | 15) | MaintenanceUnit::Pressure(8));
                match archive_gate(true,archive,archive_dependency,available_items){
                    ArchiveGate::Run=>{}
                    ArchiveGate::Starved=>{semio_plugin_reactor_app::maintenance_starved_mark();self.maintenance.archive_starved=Some("items");archive_waited=true;cx.consume_fuel(1);continue}
                    ArchiveGate::Deferred=>{semio_plugin_reactor_app::maintenance_starved_mark();cx.consume_fuel(1);continue}
                }
            }
            let Some(demand)=self.ladder_ref().maintenance_unit_demand(unit,grant.maximum_copy_bytes,cx.fuel_remaining())?else{cx.consume_fuel(1);continue};
            let (loan,grant)=if semio_plugin_ownership::bounded_ownership::plugin_grant_funds(demand,grant){(loan,grant)}else{let widened=semio_plugin_mounted_owner::covering_grant(loan,demand,cx.retained_grant());(widened,semio_plugin_ownership::bounded_ownership::original_lifecycle_grant(cx,widened))};
            if let Some((resource,_,_))=semio_plugin_ownership::bounded_ownership::plugin_grant_shortfall(demand,grant){semio_plugin_reactor_app::maintenance_starved_mark();if matches!(unit,MaintenanceUnit::Stage(14|24)|MaintenanceUnit::Pressure(14|24)){self.maintenance.archive_starved=Some(resource);archive_waited=true}cx.consume_fuel(1);continue}
            if matches!(unit,MaintenanceUnit::MediaRefusal)&&self.media.quoted_media_refusal_selected(){return self.ladder_ctx().maintenance_unit_step(unit,cx,grant)}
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
            let step=match(unit,step){(MaintenanceUnit::Stage(14|24)|MaintenanceUnit::Pressure(14|24),PluginLifecycleStep::Progress(progress))if progress==empty=>{archive_waited=true;PluginLifecycleStep::AwaitingInput{reason:"funded archive or replacement phase awaits its original host, worker or replacement owner"}},(_,step)=>step};
            match step{PluginLifecycleStep::Progress(progress)|PluginLifecycleStep::Complete(progress)if progress!=empty=>{match archive_wait_effect(matches!(unit,MaintenanceUnit::Stage(14|24)|MaintenanceUnit::Pressure(14|24)),archive_waited){ArchiveWaitEffect::Clear=>self.maintenance.archive_wait.clear(),ArchiveWaitEffect::Observe=>self.observe_archive_wait(cx),ArchiveWaitEffect::Keep=>{}}return Ok(PluginLifecycleStep::Progress(progress))},step@PluginLifecycleStep::AwaitingInput{..}=>awaiting=awaiting.or(Some(step)),step@PluginLifecycleStep::Blocked{..}=>blocked=blocked.or(Some(step)),PluginLifecycleStep::Progress(_)|PluginLifecycleStep::Complete(_)=>{}}
        }
        if archive_waited {
            self.observe_archive_wait(cx);
        } else {
            self.maintenance.archive_wait.clear();
        }
        if awaiting.is_none() && self.ladder_ref().document_archive_waits_for_host() {
            awaiting=Some(PluginLifecycleStep::AwaitingInput { reason: "retained archive load awaits original host polling or acknowledgement" });
        }
        Ok(awaiting.or(blocked).unwrap_or_else(||if self.maintenance_terminal_is_empty(){PluginLifecycleStep::Complete(empty)}else{PluginLifecycleStep::Progress(empty)}))
    }
}
