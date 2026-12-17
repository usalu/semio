from pathlib import Path
import re
ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text()
scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
scope["changed_files"]((ticket/"cold-authority-registry.DRAFT.patch").read_text())
scope["changed_files"]((ticket/"cold-turn-owned.DRAFT.patch").read_text())
path=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/📥️cold-pair/🦀️.rs").resolve()
text=scope["staged"][path]
start=text.index("pub struct ColdDocumentPairLoad {")
end=text.index("#[doc(hidden)]\npub struct ColdDocumentPairIngressRegistry",start)
snippet=text[start:end]
snippet=snippet.replace("semio_plugin_actor_host::cold_authority::", "crate::cold_authority::")
snippet=snippet.replace("semio_plugin_actor_host::cold_fault::", "crate::carrier::").replace("semio_plugin_actor_host::cold_terminal::", "crate::terminal_slot::")
prefix="""use std::{cell::RefCell,rc::Rc};
use semio_framework::kernel::{ActorInstanceLifetime,ColdDocumentPairCursor};
use crate::cold_authority::ColdPairAuthority as ColdDocumentPairOwner;
extern crate semio_os_kernel as store;
"""
test="""\n#[test]
fn cold_constructor_uses_verified_owner_identity() {
    use semio_framework::kernel::{ColdDocumentPairHeader,ColdDocumentPairFrontier,ColdDocumentPairPage};
    let lifetime=ActorInstanceLifetime{activation_generation:41,instance_id:7,guest_lifetime:13};
    let pack=b"pack".to_vec();let spr=b"history".to_vec();let mut both=pack.clone();both.extend_from_slice(&spr);
    let header=ColdDocumentPairHeader{lifetime,transfer_generation:23,descriptor_sha256:[17;32],baseline_frontier:ColdDocumentPairFrontier{document_id:"doc".into(),head_edit_ordinal:7,head_edit_id:"edit".into(),last_commit_seq:5,chain_sha256:[34;32]},pack_sha256:semio_framework_hash::Sha256::digest(&pack),spr_sha256:semio_framework_hash::Sha256::digest(&spr),aggregate_sha256:semio_framework_hash::Sha256::digest(&both),pack_length:pack.len() as u64,spr_length:spr.len() as u64,page_count:1};
    let mut authority=ColdDocumentPairOwner::reserve(header.clone()).unwrap();
    authority.accept(&ColdDocumentPairPage{header:header.clone(),page_index:0,bytes:both}).unwrap();
    assert!(authority.finish_receiving());assert!(authority.claim_loading(lifetime,23,Some(lifetime)));
    let files=authority.files();let owner=Rc::new(RefCell::new(authority));
    let load=ColdDocumentPairLoad{owner:Rc::clone(&owner),files,finished:false};
    let mut pending=ColdPairDocumentLoad::new(load);
    assert_eq!(pending.operation,(1u64<<63)|23);
    assert_eq!(pending.cursor,header.cursor(0));
    assert_eq!(pending.archive.parent_pack,pack);assert_eq!(pending.archive.parent_spr,spr);
    let mut caller=crate::fixture::OriginalFixtureCaller::admit().unwrap();
    caller.host_turn(|cx|{assert!(pending.issue_cold_witness(Some(lifetime),cx).is_err());Ok(())}).unwrap();
    pending.admitted=true;let operation=pending.operation;pending.operation^=1;
    caller.host_turn(|cx|{assert!(pending.issue_cold_witness(Some(lifetime),cx).is_err());Ok(())}).unwrap();
    pending.operation=operation;
    assert!(caller.host_turn(|cx|pending.begin_cold_turn(cx)).unwrap());
    let mut prepared=false;for _ in 0..50 {if caller.host_turn(|cx|pending.prepare_cold_witness(Some(lifetime),cx)).unwrap(){prepared=true;break}}
    assert!(prepared);assert!(pending.cold_witness.is_some());
    struct App;impl crate::PluginApp for App {}
    struct Resident;impl crate::requests::ActivationOwner for Resident {fn activation_is_live(&self)->bool{true}}
    let resident=std::sync::Arc::new(Resident);let activation=crate::requests::ActivationLease::from_owner(&resident);
    let runtime=crate::life_instance_registry::PluginRuntime::<App>{attachment:std::cell::RefCell::new(crate::attachment::ColdArchiveAttachment::empty()),activation,fault:std::cell::RefCell::new(None),ack_failures:std::cell::Cell::new(0),marker:std::marker::PhantomData};
    caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|{assert!(!pending.attach_cold_witness(&runtime,Some(lifetime),cx)?);Ok(())})}).unwrap();
    assert!(pending.cold_witness.is_some());assert!(caller.host_turn(|cx|pending.attach_cold_witness(&runtime,Some(lifetime),cx)).unwrap());
    assert!(pending.cold_witness.is_none());assert!(pending.cold_attached);
    let mut foreign=crate::fixture::OriginalFixtureCaller::admit().unwrap();
    foreign.host_turn(|cx|{assert!(pending.attach_cold_witness(&runtime,Some(lifetime),cx).is_err());Ok(())}).unwrap();
    foreign.retire_host().unwrap();
    assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|runtime.attachment.borrow_mut().close(&runtime.activation,cx))).unwrap());
    let op=pending.operation;
    for _ in 0..20 {if caller.host_turn(|cx|pending.cold_fault.prepare(op,cx)).unwrap(){break}}
    assert!(caller.host_turn(|cx|pending.cold_terminal.open(op,cx)).unwrap());
    let mut fault=Some(crate::Fault::new(crate::FaultOrigin::Plugin,"cold.turn","cancel before terminal"));
    assert!(caller.host_turn(|cx|pending.cold_fault.accept(op,&mut fault,cx)).unwrap());
    for _ in 0..19 {caller.host_turn(|cx|pending.cold_fault.advance(op,cx)).unwrap();}
    let mut closed=false;for _ in 0..10000 {if caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.close_cold_turn(cx))).unwrap(){closed=true;break}}
    assert!(closed);
    assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.set_cold_phase(1,1,cx))).unwrap());
    assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.set_cold_flag(1,cx))).unwrap());
    caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|cx.with_original_retirement(|cx|{assert!(pending.finish_cold_turn(cx)?.is_none());Ok(())}))}).unwrap();
    let (kind,bytes)=caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.finish_cold_turn(cx))).unwrap().unwrap();assert_eq!(kind,1);assert!(bytes.is_none());
    assert!(!caller.host_turn(|cx|pending.issue_cold_witness(Some(lifetime),cx)).unwrap());
    caller.retire_host().unwrap();
    drop(pending);assert!(owner.borrow_mut().close_step().closed);
}
"""
(ticket/"🗑️generated/cold-authority/constructor.rs").write_text(prefix+snippet+test)
print("Extracted exact staged verified-owner constructor fixture.")
