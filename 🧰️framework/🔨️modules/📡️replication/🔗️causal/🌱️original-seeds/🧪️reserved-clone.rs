//! 🧪️ A DAG holding reserved seeds stays usable by ingest: its clone is the published state, never an assert, and the
//! reservation it issued returns cleanly once that clone replaces it.
use super::*;
fn fund(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth.max(1)}}
fn retire(text:String){let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::new(text).map_err(|(e,_)|e).unwrap();while !owner.terminal_is_empty(){let d=owner.next_demand(4096).unwrap();let _=crate::component::original_clone_tests::stepped(&mut owner,fund(d));}}
fn close(dag:&mut MutationDag){while let Some(owner)=dag.take_one_close_owner(){match owner{MutationDagCloseOwner::Identity(text)=>retire(text),MutationDagCloseOwner::Envelope(_)=>panic!("fixture has original identity rows")}}while !dag.backing_is_empty(){let release=dag.next_backing_release_byte_demand();let _=dag.close_backing_step(1,release);}}
fn identity(text:&str)->semio_framework_replication_ids::MutationId{semio_framework_replication_ids::MutationId(text.into())}
#[test]
fn a_reserved_dag_clones_its_published_state_and_the_replaced_reservation_returns(){
    let f:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut dag=MutationDag::new();
    for id in f["existing"].as_array().unwrap(){dag.seed_applied(identity(id.as_str().unwrap())).unwrap();}
    let mut owner=Some(dag.admit_original_seeds(fund(MutationDag::original_seed_birth_demands())).unwrap().unwrap().0);
    let staged=f["staged"][0].as_str().unwrap();
    let mut pending=Some(identity(staged));
    for _ in 0..100_000{if pending.is_none(){break}let d=dag.original_seed_append_demands();let _=dag.stage_original_seed(owner.as_ref().unwrap(),&mut pending,fund(d)).unwrap();}
    let mut copy=dag.clone();
    assert!(!copy.original_seed_is_applied(staged),"the copy holds only what was published");
    assert!(copy.original_seed_is_applied(f["existing"][0].as_str().unwrap()));
    copy.seed_applied(identity("remote#0")).expect("the copy accepts a remote identity");
    assert!(!dag.original_seeds_preempted(owner.as_ref().unwrap()),"cloning alone leaves the reservation in place");
    dag.abandon_original_seeds();
    assert!(dag.original_seeds_preempted(owner.as_ref().unwrap()));
    let d=dag.original_seed_abort_demands(owner.as_ref().unwrap()).unwrap();
    assert!(dag.abort_original_seed_step(&mut owner,fund(d)).unwrap().unwrap().0.is_none());
    assert!(owner.is_none());
    close(&mut dag);
    close(&mut copy);
}
