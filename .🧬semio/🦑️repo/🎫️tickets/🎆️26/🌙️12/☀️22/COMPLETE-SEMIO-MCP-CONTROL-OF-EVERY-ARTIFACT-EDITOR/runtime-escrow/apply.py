"""The escrow refusal names its axis and amounts, and a law shows when it can happen. apply.py live | apply.py copy (copy only between builds)."""
import os,sys
ROOT='/Users/ueli/Documents/semio'; BASE=ROOT if sys.argv[1]=='live' else ROOT+'/.cache/native-mcp/src'
G='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔔️wake/📃️policy/📥️operation/🪙️guest/'
def edit(path,mark,old,new):
    p=os.path.join(BASE,path); s=open(p,encoding='utf8').read()
    if mark in s: return
    assert s.count(old)==1,(p,old[:90],s.count(old))
    open(p,'w',encoding='utf8').write(s.replace(old,new)); print('edited',path)
edit(G+'🌱️escrow.rs','purpose scope: axis=','return Err(invalid("escrow exceeds its genuine issued purpose scope"))}Ok(())}',
 'return Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,format!("escrow exceeds its genuine issued purpose scope: axis={axis}, scope={cap}, fresh={fresh}, redeemed={redeemed}, held={held}, purpose={:?}",origin.descriptor.purpose)))}Ok(())}')
p=os.path.join(BASE,G+'🧪️tests/issued-origin.rs'); s=open(p,encoding='utf8').read()
law='''
#[test]
fn held_escrow_stays_with_its_origin_and_only_a_grant_below_its_own_claims_refuses() {
 let setup:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let caps:GuestRelayOperationCaps=serde_json::from_value(setup["caps"].clone()).unwrap();
 let request:GuestRelayOperationRequest=serde_json::from_value(setup["cases"][0]["request"].clone()).unwrap();
 let driver=caps.issue(request,||Some(1000),Box::new(||false)).unwrap();
 let (mut actual,mut lease)=(Some(Producer(true)),None);
 for _ in 0..64{
  driver.dispatch_admission_step(false,|_,cx|GuestRelayAdmissionCall{execution:None,result:(||{if lease.is_none(){cx.admit_original_native(&mut actual,&mut lease)?;}Ok(())})()}).unwrap();
  if lease.is_some(){break;}
 }
 let mut lease=lease.unwrap();
 let producer=lease.recipient_identity();
 let seed=(0..64).find_map(|_|driver.admit_guest_subloan_inner(&mut lease,GuestRelayGuestPurpose::Infrastructure,false,None).unwrap()).unwrap();
 driver.receive_guest_subloan(seed,seed.budget().input,Default::default(),0).unwrap();
 let total=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:8};
 let release=3;
 let issued=|grant:RetainedCloneGrant|{let budget=seed.budget();IssuedOrigin::new(GuestRelayGuestSubloan{budget:semio_framework_actor::OriginalJobBudget{retained_policy:grant,..budget},..seed},producer)};
 let claim=|origin:&mut IssuedOrigin,held:u64|GuestEscrowBook::check_origin_axis(origin,[held,0,0],0,release).and_then(|()|GuestEscrowBook::apply_origin_axis(origin,release,[held,0,0]));
 let mut ledger=GuestLedger::default();
 let mut older=issued(total);
 claim(&mut older,1000).unwrap();
 ledger.accounts[1].escrow_held=GuestUsage{release:1000,..Default::default()};
 ledger.accounts[1].observed=GuestUsage{release:3000,..Default::default()};
 let narrowed=ledger.logical_remaining(GuestRelayGuestPurpose::Infrastructure,total).unwrap();
 assert_eq!(narrowed.maximum_release_bytes,96);
 claim(&mut older,0).unwrap();
 claim(&mut issued(narrowed),0).unwrap();
 let refused=claim(&mut issued(narrowed),1000).unwrap_err().to_string();
 assert!(refused.contains("purpose scope: axis=3, scope=96, fresh=0, redeemed=0, held=1000"),"{refused}");
 ledger.renew();
 let renewed=ledger.logical_remaining(GuestRelayGuestPurpose::Infrastructure,total).unwrap();
 assert_eq!(renewed.maximum_release_bytes,3096);
 claim(&mut issued(renewed),1000).unwrap();
 drop(lease);
 for _ in 0..256{if driver.close_root_step().unwrap(){break}}
 assert!(driver.operation_terminal_is_empty().unwrap());
}
'''
if 'held_escrow_stays_with_its_origin' not in s: open(p,'w',encoding='utf8').write(s+law); print('law added')
# what one command took of the operation stock, read before it is renewed
H='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/'
edit(H+'🔔️wake/📃️policy/📥️operation/🦀️.rs','fn spent_currencies',""" /// 🔁️ Gives the next command of a long-lived operation its whole currencies back.""",""" /// ⚖️ Items, copy bytes and release bytes taken from the operation stock since it was last whole.
 pub fn spent_currencies(&self)->Option<[usize;3]>{let original=self.original.try_lock().ok()?;let(whole,left)=(original.treasury.policy().operation,original.treasury.original_remaining());Some([whole.maximum_items-left.maximum_items,whole.maximum_copy_bytes-left.maximum_copy_bytes,whole.maximum_release_bytes-left.maximum_release_bytes])}
 /// 🔁️ Gives the next command of a long-lived operation its whole currencies back.""")
edit(H+'🔁️poll/🎛️session/🦀️.rs','fn spent_currencies'," /// 🫙️ See [`GuestRelayWakeDriver::held_escrow`].\n"," /// ⚖️ See [`GuestRelayWakeDriver::spent_currencies`].\n pub fn spent_currencies(&self)->Option<[usize;3]>{self.driver.spent_currencies()}\n /// 🫙️ See [`GuestRelayWakeDriver::held_escrow`].\n")
X='🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️exchange-turns/🦀️.rs'
edit(X,'command spent=','                guest.renew_command_currencies().map_err(','                if std::env::var_os("SEMIO_ESCROW_TRACE").is_some() {\n                    eprintln!("[semio-os-mcp] command spent={:?} (items, copy bytes, release bytes)", guest.spent_currencies());\n                }\n                guest.renew_command_currencies().map_err(')
