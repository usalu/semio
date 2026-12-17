from pathlib import Path
import re
ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text()
scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
for name in ("cold-authority-owner.DRAFT.patch","cold-authority-registry.DRAFT.patch","cold-archive-active.DRAFT.patch","cold-archive-hook.DRAFT.patch","cold-fault-carrier.DRAFT.patch","cold-turn-owned.DRAFT.patch","cold-registry-pin.INCOMPLETE.patch","cold-registry-real-slot.INCOMPLETE.patch","cold-registry-unadmitted-close.DRAFT.patch","cold-registry-active-proof.INCOMPLETE.patch","cold-registry-paged-authority.INCOMPLETE.patch","cold-registry-active-release.INCOMPLETE.patch"):
 scope["changed_files"]((ticket/name).read_text())
path=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/📥️cold-pair/🦀️.rs").resolve()
text=scope["staged"][path]
start=text.index("pub struct ColdDocumentPairLoad {")
end=text.index('#[doc(hidden)]\n#[cfg(test)]\n#[path = "🧪️tests/📥️cold-pair/🦀️.rs"]',start)
snippet=text[start:end]
snippet=snippet.replace("semio_plugin_actor_host::cold_authority::", "crate::cold_authority::")
snippet=snippet.replace("semio_plugin_actor_host::registry_seal::", "crate::funded_seal::").replace("semio_plugin_actor_host::requests::ActivationLease", "crate::requests::ActivationLease")
snippet=snippet.replace("semio_plugin_actor_host::cold_fault::", "crate::carrier::").replace("semio_plugin_actor_host::cold_terminal::", "crate::terminal_slot::").replace("semio_plugin_actor_host::cold_early::", "crate::early_refusals::")
prefix="""use std::{cell::RefCell,rc::Rc};
use semio_framework::kernel::{ActorInstanceLifetime,ColdDocumentPairCursor,ColdDocumentPairPage,ColdDocumentPairApplied,ColdPairIngressStatus,COLD_PAIR_MAXIMUM_BYTES,COLD_PAIR_MAXIMUM_PAGES};
use crate::cold_authority::{ColdPairAuthority as ColdDocumentPairOwner,ColdDocumentPairCloseStep};
extern crate semio_os_kernel as store;
const COLD_PAIR_FAULT_MAXIMUM_BYTES:usize=4096;
"""
test="""\n#[test]
fn cold_registry_yields_until_source_retires_its_witness() {
    use semio_framework::kernel::{ColdDocumentPairHeader,ColdDocumentPairFrontier};
    let lifetime=ActorInstanceLifetime{activation_generation:41,instance_id:7,guest_lifetime:13};
    let pack=b"pack".to_vec();let spr=b"history".to_vec();let mut both=pack.clone();both.extend_from_slice(&spr);
    let header=ColdDocumentPairHeader{lifetime,transfer_generation:23,descriptor_sha256:[17;32],baseline_frontier:ColdDocumentPairFrontier{document_id:"doc".into(),head_edit_ordinal:7,head_edit_id:"edit".into(),last_commit_seq:5,chain_sha256:[34;32]},pack_sha256:semio_framework_hash::Sha256::digest(&pack),spr_sha256:semio_framework_hash::Sha256::digest(&spr),aggregate_sha256:semio_framework_hash::Sha256::digest(&both),pack_length:pack.len() as u64,spr_length:spr.len() as u64,page_count:1};
    let mut registry=ColdDocumentPairIngressRegistry::<1>::new();
    assert!(matches!(registry.accept_page(&ColdDocumentPairPage{header:header.clone(),page_index:0,bytes:both},Some(lifetime)),ColdPairIngressStatus::Loading(_)));
    let load=registry.begin_load(lifetime,23,Some(lifetime)).unwrap();
    let mut caller=crate::fixture::OriginalFixtureCaller::admit().unwrap();
    let mut lease=caller.host_turn(|cx|load.owner.borrow_mut().issue_lease(lifetime,23,Some(lifetime),cx)).unwrap().unwrap();
    let key=crate::instance_lifetime::NativeCloseKey(lifetime);
    registry.reserve_close_instance(key).unwrap();registry.activate_close_instance(key).unwrap();
    assert!(!registry.advance_close_one());
    assert!(!registry.close_instance_complete(key).unwrap());
    assert!(caller.host_turn(|cx|lease.release_source(cx)).unwrap());
    assert!(caller.host_turn(|cx|load.owner.borrow_mut().release_gate_source(cx)).unwrap());
    drop(load);
    assert!(registry.advance_close_one());assert!(registry.close_instance_complete(key).unwrap());registry.release_close_instance(key).unwrap();
    caller.retire_host().unwrap();
}
"""
test+=(ticket/"cold-registry-pre-attach-native.rs").read_text()
test+=(ticket/"cold-driver-native.rs").read_text()
test+=(ticket/"cold-registry-real-slot-native.rs").read_text()
test+=(ticket/"cold-registry-paged-authority-native.rs").read_text()
active_path=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs").resolve()
active_source=scope["staged"][active_path]
start_method=active_source.index("    pub fn take_registry_terminal_fault(")
end_method=active_source.index("\n    }",start_method)+len("\n    }")
method=active_source[start_method:end_method].replace("semio_plugin_decl_app::ScopedTransfer", "crate::funded_seal::ScopedTransfer")
start_release=active_source.index("    pub fn release_cold_admission_seal(")
end_release=active_source.index("\n    }",start_release)+len("\n    }")
release=active_source[start_release:end_release].replace("semio_plugin_decl_app::ScopedTransfer", "crate::funded_seal::ScopedTransfer").replace("semio_plugin_decl_app::InstalledSeal", "crate::funded_seal::InstalledSeal")
test+=(ticket/"cold-registry-active-native.rs").read_text().replace("REPLACE_ACTIVE_REGISTRY_METHOD",method).replace("REPLACE_ACTIVE_RELEASE_METHOD",release)

prefix+='#[path="'+str(ticket/"cold-signed-paged-pair.rs")+'"] pub mod signed_pages;\n'
(ticket/"🗑️generated/cold-authority/registry.rs").write_text(prefix+snippet+test)
print("Extracted staged cold registry and bounded-close fixture.")
