//! 🚦️ The pure laws that end a starved or unfunded whole-document load as a named stall instead of a silent spin. Cases: `🔣️.json`.

/// 🧮️ One archive-load step may post many owned items in one receipt (the history decoder admission alone posts 6), so it never starts in a turn whose remaining item loan is smaller.
#[doc(hidden)]
pub const DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS:usize=16;

/// ⏳️ How long a whole-document load may wait on its host, worker or replacement owner while nothing it reports moves (phase, count, fold, stage, member passes, decoded records). A hung host then ends the load as a named `plugin.document-load.failed` fault carrying the phase instead of waiting silently. The load keeps one wait witness, so real progress of any kind restarts the wait.
#[doc(hidden)]
pub const DOCUMENT_ARCHIVE_WAIT_CEILING_US:u64=120_000_000;

/// ⏳️ How long the archive unit itself may stay starved or unfunded: a tiny document loads in seconds, so a unit its grant never funds ends the load well inside the host's 150 s load wall, naming the starved resource.
#[doc(hidden)]
pub const DOCUMENT_ARCHIVE_STARVED_CEILING_US:u64=30_000_000;

/// 🚦️ What the archive gate does with one visited maintenance unit while a load is pending.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ArchiveGate{Run,Starved,Deferred}

/// 🚦️ The archive unit is `Starved` below the step minimum; any other unit that is not an archive dependency is `Deferred` at or below it, so the archive keeps the loan.
pub fn archive_gate(archive_pending:bool,unit_is_archive:bool,unit_is_archive_dependency:bool,available_items:usize)->ArchiveGate{
    if !archive_pending{return ArchiveGate::Run}
    if unit_is_archive{return if available_items<DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS{ArchiveGate::Starved}else{ArchiveGate::Run}}
    if unit_is_archive_dependency||available_items>DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS{ArchiveGate::Run}else{ArchiveGate::Deferred}
}

/// ⏳️ The ceiling that applies to the current wait: the short one while the archive unit is starved or unfunded.
pub fn archive_wait_ceiling_us(starved:bool)->u64{if starved{DOCUMENT_ARCHIVE_STARVED_CEILING_US}else{DOCUMENT_ARCHIVE_WAIT_CEILING_US}}

/// ⏳️ Whether the wait has reached its ceiling.
pub fn archive_wait_expired(waited_us:u64,starved:bool)->bool{waited_us>=archive_wait_ceiling_us(starved)}

#[cfg(test)]
mod archive_stall_policy_laws{
    use super::*;
    fn rows()->Vec<serde_json::Value>{serde_json::from_str::<serde_json::Value>(include_str!("🔣️.json")).expect("stall policy cases")["rows"].as_array().expect("rows").clone()}

    #[test]
    fn the_gate_and_the_ceilings_match_the_language_agnostic_cases(){
        for row in rows(){
            let id=row["id"].as_str().unwrap();
            if let Some(gate)=row.get("gate"){
                let want=match row["expect"].as_str().unwrap(){"run"=>ArchiveGate::Run,"starved"=>ArchiveGate::Starved,"deferred"=>ArchiveGate::Deferred,other=>panic!("{id}: unknown gate {other}")};
                let flag=|name:&str|gate[name].as_bool().unwrap();
                assert_eq!(archive_gate(flag("pending"),flag("archive"),flag("dependency"),gate["items"].as_u64().unwrap() as usize),want,"{id}");
            }
            if let Some(wait)=row.get("wait"){
                assert_eq!(archive_wait_expired(wait["waitedUs"].as_u64().unwrap(),wait["starved"].as_bool().unwrap()),row["expect"].as_bool().unwrap(),"{id}");
            }
        }
    }

    #[test]
    fn a_starved_unit_ends_a_tiny_load_well_before_the_host_load_wall(){
        assert!(DOCUMENT_ARCHIVE_STARVED_CEILING_US<DOCUMENT_ARCHIVE_WAIT_CEILING_US);
        assert!(DOCUMENT_ARCHIVE_WAIT_CEILING_US<150_000_000,"the guest ceiling must fire before the host's 150 s document load wall");
    }
}
