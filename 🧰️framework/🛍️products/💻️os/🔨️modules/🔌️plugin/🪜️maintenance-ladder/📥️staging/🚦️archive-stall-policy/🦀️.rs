//! 🚦️ The pure laws that end a starved, unfunded or silent whole-document load as a named stall instead of a spin. Cases: `🔣️.json`.
use semio_plugin_document_media::{ActiveDocumentArchiveLoadPhase,StallWait};

/// 🧮️ One archive-load step may post many owned items in one receipt (the history decoder admission alone posts 6), so it never starts in a turn whose remaining item loan is smaller.
#[doc(hidden)]
pub const DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS:usize=16;

/// 🧺️ The item units a ladder pass may always spend, whatever the clock says, so a slow or missing clock never leaves a turn with less work than a 64-item batch.
#[doc(hidden)]
pub const MAINTENANCE_PASS_ASSURED_ITEMS:usize=64;

/// ⏱️ The shortest time slice of one ladder pass; a longer host turn scales it (`semio_framework_trace::scaled_step_budget_us`).
#[doc(hidden)]
pub const MAINTENANCE_PASS_SLICE_US:u64=8_000;

/// 🎠️ Whether a ladder pass takes another unit: the assured items are unconditional, every further one needs a readable clock inside the slice.
#[doc(hidden)]
pub fn maintenance_pass_open(spent_items:usize,elapsed_us:Option<u64>,slice_us:u64)->bool{spent_items<MAINTENANCE_PASS_ASSURED_ITEMS||elapsed_us.is_some_and(|elapsed|elapsed<slice_us)}

/// ⏳️ How long a whole-document load may stall, starved on a resource or waiting on an owner, while nothing it reports moves. A tiny document loads in seconds, so the stall ends the load well inside the host's 150 s load wall as a named `plugin.document-load.failed` fault. The load keeps one wait witness, so real progress of any kind restarts the wait.
#[doc(hidden)]
pub const DOCUMENT_ARCHIVE_WAIT_CEILING_US:u64=30_000_000;

/// 🔢️ How many consecutive host status polls may observe an unchanged `completed` before the load stalls, whatever the wall clock says: a slow host (one poll per several seconds) reaches this ceiling deterministically instead of waiting out the wall time. Declared first in `🔣️.json` (`ceilings.waitPolls`).
#[doc(hidden)]
pub const DOCUMENT_ARCHIVE_WAIT_CEILING_POLLS:u64=64;

/// 🚦️ What the archive gate does with one visited maintenance unit while a load is pending.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ArchiveGate{Run,Starved,Deferred}

/// 🚦️ The archive unit is `Starved` below the step minimum; any other unit that is not an archive dependency is `Deferred` at or below it, so the archive keeps the loan.
pub fn archive_gate(archive_pending:bool,unit_is_archive:bool,unit_is_archive_dependency:bool,available_items:usize)->ArchiveGate{
    if !archive_pending{return ArchiveGate::Run}
    if unit_is_archive{return if available_items<DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS{ArchiveGate::Starved}else{ArchiveGate::Run}}
    if unit_is_archive_dependency||available_items>DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS{ArchiveGate::Run}else{ArchiveGate::Deferred}
}

/// 🎡️ Ladder positions `0..FIXED_PRIORITY_POSITIONS` are fixed-priority units visited in the same order every pass; every later position rotates with the persisted stage cursor.
#[doc(hidden)]
pub const FIXED_PRIORITY_POSITIONS:usize=15;

/// 🎡️ Fairness across passes: a pass that a fixed-priority unit ended with progress is followed by a pass that visits only the rotating stages, so a fixed unit that always reports progress can no longer starve the archive or any other stage; every rotating stage is reached within `2 x stages` passes.
pub fn ladder_visits_position(previous_pass_won_by_fixed:bool,position:usize)->bool{!previous_pass_won_by_fixed||position>=FIXED_PRIORITY_POSITIONS}

/// ⏳️ Whether the wait has reached its ceiling.
pub fn archive_wait_expired(waited_us:u64)->bool{waited_us>=DOCUMENT_ARCHIVE_WAIT_CEILING_US}

/// 🪪️ The owner a funded archive phase waits on while its quote is funded and nothing moves.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ArchiveWaitOwner{Host,ReplacementOwner,HistoryDecoder,Guest}

/// 🪪️ The owner of a funded stall: the original host once no archive phase is runnable, the replacement owner while members or the replacement are awaited, the history decoder while the parent decodes, and the guest itself for every phase it runs alone.
pub fn archive_wait_owner(phase:ActiveDocumentArchiveLoadPhase,awaits_host:bool)->ArchiveWaitOwner{
    use ActiveDocumentArchiveLoadPhase as Phase;
    if awaits_host{return ArchiveWaitOwner::Host}
    match phase{
        Phase::AwaitingMembers|Phase::AwaitReplacement=>ArchiveWaitOwner::ReplacementOwner,
        Phase::DecodeParent=>ArchiveWaitOwner::HistoryDecoder,
        _=>ArchiveWaitOwner::Guest,
    }
}

/// 🔢️ Whether the poll count has reached its ceiling.
pub fn archive_polls_expired(polls:u64)->bool{polls>=DOCUMENT_ARCHIVE_WAIT_CEILING_POLLS}

/// 🗣️ The cause a funded stall reports: it names the owner and says when the stall is guest-internal.
pub fn archive_wait_cause(owner:ArchiveWaitOwner)->&'static str{
    match owner{
        ArchiveWaitOwner::Host=>"its original host never polled or acknowledged the load (owner: host)",
        ArchiveWaitOwner::ReplacementOwner=>"its store replacement owner never answered (owner: replacement)",
        ArchiveWaitOwner::HistoryDecoder=>"its history decoder owner never answered (owner: decoder)",
        ArchiveWaitOwner::Guest=>"the guest itself made no progress in a funded phase; no host, worker or replacement owner is pending (guest-internal stall, owner: guest)",
    }
}

/// 🗣️ The cause a starved stall reports: it names the starved axis.
pub fn archive_starved_cause(axis:&str)->String{format!("its archive unit stayed starved on {axis} and its grant never funded the quoted phase")}

/// 🔬️ What one observed turn of a stalled load measured.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ArchiveStallObservation{pub waited_us:u64,pub polls:u64,pub axis:Option<&'static str>,pub expired:bool}

/// 🛡️ The stall witness of the maintenance ladder: every turn that ends with a pending load and no archive progress observes it, so no exit path can spin without arming the ceiling. The host's status polls observe the same ceiling keyed on the load's completed count, so a load whose ladder turns are never armed still ends as a fault. A missing clock falls back to the monotone observation counter of `StallWait`.
#[derive(Clone,Copy,Debug,Default)]
pub struct ArchiveStallTracker{wait:StallWait<()>,poll:StallWait<u64>,polled:Option<(u64,u64)>,axis:Option<&'static str>}

impl ArchiveStallTracker{
    /// 🔄️ Starts a ladder pass: the starved axis is named again by whatever starves in it.
    pub fn begin_pass(&mut self){self.axis=None}
    /// 🏷️ Names the first resource or cause that starved the archive in this pass.
    pub fn starve(&mut self,axis:&'static str){self.axis.get_or_insert(axis);}
    /// 🏷️ The axis named in this pass, if any.
    pub fn axis(&self)->Option<&'static str>{self.axis}
    /// ✅️ Archive progress restarts the wait.
    pub fn clear(&mut self){self.wait.clear()}
    /// ✅️ Proven archive dependency progress restarts both independent witnesses.
    pub fn progress(&mut self){self.clear();self.clear_poll()}
    /// 👁️ A status poll that saw a load at `completed` operations done; it expires when `completed` stayed unchanged for the wall ceiling or for the poll-count ceiling, whichever is reached first, whether or not any ladder turn ran. A load that is no longer `live` already carries its fault or cancel and only retires what it held: it restarts both waits and never expires again, so its fault is raised once.
    pub fn observe_poll(&mut self,now_us:Option<u64>,completed:u64,live:bool)->ArchiveStallObservation{
        if !live{self.clear_poll();return ArchiveStallObservation{waited_us:0,polls:0,axis:self.axis,expired:false}}
        let waited_us=self.poll.observe(now_us,completed);
        let polls=match self.polled{Some((seen,polls))if seen==completed=>polls.saturating_add(1),_=>0};
        self.polled=Some((completed,polls));
        ArchiveStallObservation{waited_us,polls,axis:self.axis,expired:archive_wait_expired(waited_us)||archive_polls_expired(polls)}
    }
    /// ✅️ A terminal load restarts the poll wait and the poll count.
    pub fn clear_poll(&mut self){self.poll.clear();self.polled=None}
    /// 👁️ Counts one more stalled turn.
    pub fn observe(&mut self,now_us:Option<u64>)->ArchiveStallObservation{
        let waited_us=self.wait.observe(now_us,());
        ArchiveStallObservation{waited_us,polls:0,axis:self.axis,expired:archive_wait_expired(waited_us)}
    }
}

#[cfg(test)]
mod archive_stall_policy_laws{
    use super::*;
    fn cases()->serde_json::Value{serde_json::from_str(include_str!("🔣️.json")).expect("stall policy cases")}
    fn phase(name:&str)->ActiveDocumentArchiveLoadPhase{
        use ActiveDocumentArchiveLoadPhase as Phase;
        match name{"DecodeParent"=>Phase::DecodeParent,"DecodeHead"=>Phase::DecodeHead,"MergeParent"=>Phase::MergeParent,"HydrateParent"=>Phase::HydrateParent,"AwaitingMembers"=>Phase::AwaitingMembers,"BeginMember"=>Phase::BeginMember,"FillMember"=>Phase::FillMember,"RetireMemberSource"=>Phase::RetireMemberSource,"AdmitMember"=>Phase::AdmitMember,"SealMembers"=>Phase::SealMembers,"AwaitReplacement"=>Phase::AwaitReplacement,"Terminal"=>Phase::Terminal,other=>panic!("unknown phase {other}")}
    }
    fn owner(name:&str)->ArchiveWaitOwner{match name{"host"=>ArchiveWaitOwner::Host,"replacement"=>ArchiveWaitOwner::ReplacementOwner,"decoder"=>ArchiveWaitOwner::HistoryDecoder,"guest"=>ArchiveWaitOwner::Guest,other=>panic!("unknown owner {other}")}}

    #[test]
    fn the_gate_and_the_ceiling_match_the_language_agnostic_cases(){
        for row in cases()["rows"].as_array().expect("rows"){
            let id=row["id"].as_str().unwrap();
            if let Some(gate)=row.get("gate"){
                let want=match row["expect"].as_str().unwrap(){"run"=>ArchiveGate::Run,"starved"=>ArchiveGate::Starved,"deferred"=>ArchiveGate::Deferred,other=>panic!("{id}: unknown gate {other}")};
                let flag=|name:&str|gate[name].as_bool().unwrap();
                assert_eq!(archive_gate(flag("pending"),flag("archive"),flag("dependency"),gate["items"].as_u64().unwrap() as usize),want,"{id}");
            }
            if let Some(wait)=row.get("wait"){
                assert_eq!(archive_wait_expired(wait["waitedUs"].as_u64().unwrap()),row["expect"].as_bool().unwrap(),"{id}");
            }
        }
    }

    #[test]
    fn a_ladder_pass_is_bounded_by_its_time_slice_beyond_the_assured_items(){
        for row in cases()["passes"].as_array().expect("passes"){
            let id=row["id"].as_str().unwrap();
            assert_eq!(maintenance_pass_open(row["spentItems"].as_u64().unwrap() as usize,row["elapsedUs"].as_u64(),row["sliceUs"].as_u64().unwrap()),row["expect"].as_bool().unwrap(),"{id}");
        }
    }

    #[test]
    fn a_funded_stall_names_the_owner_of_its_phase_and_says_when_it_is_guest_internal(){
        for row in cases()["owners"].as_array().expect("owners"){
            let id=row["id"].as_str().unwrap();
            let got=archive_wait_owner(phase(row["phase"].as_str().unwrap()),row["awaitsHost"].as_bool().unwrap());
            assert_eq!(got,owner(row["owner"].as_str().unwrap()),"{id}");
            assert!(archive_wait_cause(got).contains(&format!("owner: {}",row["owner"].as_str().unwrap())),"{id}");
        }
        assert!(archive_wait_cause(ArchiveWaitOwner::Guest).contains("guest-internal"));
    }

    #[test]
    fn every_stall_scenario_ends_as_a_typed_fault_with_its_axis_within_the_ceiling(){
        for scenario in cases()["scenarios"].as_array().expect("scenarios"){
            let id=scenario["id"].as_str().unwrap();
            let mut tracker=ArchiveStallTracker::default();
            let mut observed=0u64;
            let mut fault=None;
            'turns:for turn in scenario["turns"].as_array().unwrap(){
                for _ in 0..turn["repeat"].as_u64().unwrap_or(1){
                    if let Some(completed)=turn["pollCompleted"].as_u64(){
                        observed+=1;
                        let seen=tracker.observe_poll(turn["nowUs"].as_u64(),completed,turn["live"].as_bool().unwrap_or(true));
                        if seen.expired{fault=Some(seen);break 'turns}
                        continue
                    }
                    tracker.begin_pass();
                    if turn["progress"].as_bool().unwrap_or(false){tracker.progress();continue}
                    if let Some(axis)=turn["axis"].as_str(){tracker.starve(Box::leak(axis.to_owned().into_boxed_str()))}
                    observed+=1;
                    let seen=tracker.observe(turn["nowUs"].as_u64());
                    if seen.expired{fault=Some(seen);break 'turns}
                }
            }
            let fault=fault.unwrap_or_else(||panic!("{id}: the stall never became a fault"));
            assert_eq!(fault.axis,scenario["expectAxis"].as_str(),"{id}");
            assert_eq!(observed,scenario["expectObservation"].as_u64().unwrap(),"{id}");
            if scenario["expectBy"].as_str()==Some("polls"){
                assert!(fault.polls>=DOCUMENT_ARCHIVE_WAIT_CEILING_POLLS&&fault.waited_us<DOCUMENT_ARCHIVE_WAIT_CEILING_US,"{id}: {fault:?}");
                continue
            }
            assert!(fault.waited_us>=DOCUMENT_ARCHIVE_WAIT_CEILING_US&&fault.waited_us<DOCUMENT_ARCHIVE_WAIT_CEILING_US+scenario["slackUs"].as_u64().unwrap(),"{id}: {fault:?}");
        }
        for scenario in cases()["holds"].as_array().expect("holds"){
            let id=scenario["id"].as_str().unwrap();
            let mut tracker=ArchiveStallTracker::default();
            for turn in scenario["turns"].as_array().unwrap(){
                for _ in 0..turn["repeat"].as_u64().unwrap_or(1){
                    if let Some(completed)=turn["pollCompleted"].as_u64(){
                        assert!(!tracker.observe_poll(turn["nowUs"].as_u64(),completed,turn["live"].as_bool().unwrap_or(true)).expired,"{id}");
                        continue
                    }
                    tracker.begin_pass();
                    if turn["progress"].as_bool().unwrap_or(false){tracker.progress();continue}
                    assert!(!tracker.observe(turn["nowUs"].as_u64()).expired,"{id}");
                }
            }
        }
    }

    #[test]
    fn a_fixed_unit_that_always_progresses_cannot_starve_a_rotating_stage(){
        for row in cases()["fairness"].as_array().expect("fairness"){
            let id=row["id"].as_str().unwrap();
            let (stages,start,target,positions)=(row["stages"].as_u64().unwrap() as usize,row["cursor"].as_u64().unwrap() as usize,row["target"].as_u64().unwrap() as usize,row["positions"].as_u64().unwrap() as usize);
            let always_progressing_fixed=row["alwaysProgressingFixed"].as_bool().unwrap();
            let (mut cursor,mut previous_fixed,mut reached)=(start,false,None);
            for pass in 1..=2*stages{
                let skip=previous_fixed;
                previous_fixed=false;
                for position in 0..positions{
                    if !ladder_visits_position(skip,position){continue}
                    if position<FIXED_PRIORITY_POSITIONS{
                        if always_progressing_fixed&&position==row["fixedPosition"].as_u64().unwrap() as usize{previous_fixed=true;break}
                        continue
                    }
                    let stage=(cursor+position-FIXED_PRIORITY_POSITIONS)%stages;
                    if stage==target{reached=Some(pass);}
                    if stage==target||row["everyStageProgresses"].as_bool().unwrap_or(false){cursor=(stage+1)%stages;break}
                }
                if reached.is_some(){break}
            }
            let pass=reached.unwrap_or_else(||panic!("{id}: the target stage was never visited"));
            assert!(pass<=row["maximumPasses"].as_u64().unwrap() as usize,"{id}: reached after {pass} passes");
        }
        assert!(ladder_visits_position(false,0)&&!ladder_visits_position(true,FIXED_PRIORITY_POSITIONS-1)&&ladder_visits_position(true,FIXED_PRIORITY_POSITIONS));
    }

    #[test]
    fn the_ceilings_are_the_declared_ones_and_a_slow_host_reaches_the_poll_ceiling(){
        let ceilings=&cases()["ceilings"];
        assert_eq!(DOCUMENT_ARCHIVE_WAIT_CEILING_US,ceilings["waitUs"].as_u64().unwrap());
        assert_eq!(DOCUMENT_ARCHIVE_WAIT_CEILING_POLLS,ceilings["waitPolls"].as_u64().unwrap());
        assert_eq!(semio_plugin_document_media::STALL_WAIT_CREDIT_US,ceilings["creditUs"].as_u64().unwrap());
        let mut tracker=ArchiveStallTracker::default();
        for poll in 1..DOCUMENT_ARCHIVE_WAIT_CEILING_POLLS{assert!(!tracker.observe_poll(Some(1),7,true).expired,"poll {poll}")}
        assert!(!tracker.observe_poll(Some(1),8,true).expired,"a changed `completed` restarts the count");
        for _ in 1..DOCUMENT_ARCHIVE_WAIT_CEILING_POLLS{assert!(!tracker.observe_poll(Some(1),8,true).expired)}
        assert!(tracker.observe_poll(Some(1),8,true).expired);
        tracker.clear_poll();
        assert!(!tracker.observe_poll(Some(1),8,true).expired&&tracker.observe_poll(Some(1),8,true).polls==1);
        for _ in 0..2*DOCUMENT_ARCHIVE_WAIT_CEILING_POLLS{assert!(!tracker.observe_poll(Some(1),8,false).expired,"a faulted load is not stalled again")}
        assert!(!tracker.observe_poll(Some(1),8,true).expired,"the faulted wait restarted the count");
    }

    #[test]
    fn the_stall_ceiling_ends_a_tiny_load_well_before_the_host_load_wall(){
        assert!(DOCUMENT_ARCHIVE_WAIT_CEILING_US<150_000_000,"the guest ceiling must fire before the host's 150 s document load wall");
    }
}
