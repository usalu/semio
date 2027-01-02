from pathlib import Path
import difflib,hashlib,json,os
root=Path.cwd();ticket=Path(__file__).parent
base=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard")
changes={}
def put(path,text):
 p=root/path
 if path in changes: before=changes[path][0]
 else: before=p.read_text() if p.exists() else ""
 changes[path]=[before,text]
def read(path):return (root/path).read_text()
def replace_once(text,before,after):
 if text.count(before)!=1: raise ValueError(before[:100])
 return text.replace(before,after,1)
shard=base/"🦀️.rs";s=read(shard)
s=replace_once(s,"/// 📏️ Fixed OriginalRange packet extent.\npub const ORIGINAL_RANGE_SOURCE_BYTES: usize = 156;\n#[path = \"🎟️grant/📨️event/range-wire.rs\"]\nmod range_wire;","pub use semio_plugin_host_shard_custody::ORIGINAL_RANGE_SOURCE_BYTES;")
s=replace_once(s,"#[path=\"🎟️grant/📨️event/🦀️.rs\"]\nmod original_event;\nuse original_event::OriginalShardEvent;","use semio_plugin_host_shard_custody::original_event;\nuse original_event::OriginalShardEvent;")
a=s.index("#[path = \"📨️shard-frame-and-budget-bridge/🦀️.rs\"]");b=s.index("#[path = \"📊️shard-outcome-and-loop-state/🦀️.rs\"]",a)
s=s[:a]+"pub use semio_plugin_host_shard_custody::{IssuedShardRetainedRecipient, IssuedShardTurn, ShardFrame, to_actor_turn_result, turn_budget_from_grant, turn_events, ShardOutcome};\nuse semio_plugin_host_shard_custody::{SHARD_TURN_ADMITTED_JOBS_MAXIMUM, to_actor_turn_result_in_place};\n\n"+s[b:]
s=replace_once(s,"{FixedNativeRangeCloseStep, JobAuthority, ShardLoop, ShardOutcome}","{FixedNativeRangeCloseStep, JobAuthority, ShardLoop}")
s=replace_once(s,"#[path=\"🪪️identity/🦀️.rs\"]\npub mod identity;","pub use semio_plugin_host_shard_custody::identity;")
put(shard,s)
outcome=base/"📊️shard-outcome-and-loop-state/🦀️.rs";s=read(outcome);a=s.index("/// 📤️ Owned pack-coded outcome");b=s.index("/// 📏 One in-place close step");wire=s[a:b];put(outcome,s[:a]+s[b:])
new=base/"📨️custody";put(new/"outcome.rs","//! 📤️ The owned shard outcome wire.\nuse super::*;\n"+wire)
newroot="//! 📨️ Original shard Event custody and its native wire vocabulary.\nuse semio_framework_actor::{ActorId,OriginalActorGuestReturn,Envelope,JobCheckpoint,JobOperation,JobPublication,JobReplayRequest,JobTurn,Payload,ShardTransport};\npub use semio_framework_actor::RetainedTurnInput;\nuse semio_framework::kernel::{Budget,Effect,Event,JobPlacement,RequestOutcome,TurnResult};\nuse semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};\nuse std::mem::size_of;\npub const ORIGINAL_RANGE_SOURCE_BYTES:usize=156;\n#[path=\"../🎟️grant/📨️event/range-wire.rs\"] mod range_wire;\n#[path=\"../📨️shard-frame-and-budget-bridge/🦀️.rs\"] mod frame;\npub use frame::{IssuedShardRetainedRecipient,IssuedShardTurn,ShardFrame,to_actor_turn_result,turn_budget_from_grant,turn_events,SHARD_TURN_ADMITTED_JOBS_MAXIMUM,to_actor_turn_result_in_place};\n#[path=\"outcome.rs\"] mod outcome;\npub use outcome::ShardOutcome;\n#[path=\"../🎟️grant/📨️event/🦀️.rs\"] pub mod original_event;\n"
newroot+="#[path=\"../🪪️identity/🦀️.rs\"] pub mod identity;\n"
put(new/"🦀️.rs",newroot)
event=base/"🎟️grant/📨️event/🦀️.rs";ev=read(event).replace("pub(super)","pub")
for field in ("range_packet","range_wire","range_copy","range_copy_receipt","input"): ev=replace_once(ev,"pub "+field+":",field+":")
for method in ("checkout_result_receiving","pending_result_for_receiving","receive_result_progress","captured_range","close_range_capture"): ev=replace_once(ev,"pub fn "+method+"(","pub(crate) fn "+method+"(")
put(event,ev+(ticket/"shard-custody-adapter.rs").read_text())
for n in ("range-source.rs","range-recipient-copy.rs","range-recipient-wire.rs"):
 path=event.parent/n;v=read(path).replace("pub(crate)","pub")
 if n=="range-source.rs":v=v.replace("pub(super) use recipient_copy::{OriginRangeCopy, OriginRangeCopyReceipt};","pub use recipient_copy::{OriginRangeCopy, OriginRangeCopyReceipt};")
 if n=="range-recipient-wire.rs":
  for method in ("close_status","owner","prepare_wire","demand","owner_address","record_origin_wire"): v=replace_once(v,"pub fn "+method+"(","pub(crate) fn "+method+"(")
  v=replace_once(v,"pub fn reserve_wire_move<","pub(crate) fn reserve_wire_move<")
 put(path,v)
laws=event.parent/"range-source-tests.rs";law=read(laws).replace("event.input.checkout_guest(","event.checkout_guest(").replace("event.input.return_actor_turn()","event.return_actor_turn()")
needle="    let dispatched = event.checkout_guest(root.grant).unwrap().unwrap();\n"
probe="    let mut foreign=dispatched; foreign.epoch^=1;\n    assert!(event.guest_policy(foreign).is_err());\n    assert!(event.original_mut_for_guest(foreign).is_err());\n    assert_eq!(event.issued_input(),Some(&root));\n    assert!(event.guest_policy(dispatched).is_ok());\n"
if law.count(needle)<1:raise ValueError("range checkout test anchor")
law=law.replace(needle,needle+probe,1);put(laws,law)
frame=base/"📨️shard-frame-and-budget-bridge/🦀️.rs";f=read(frame).replace("pub(super)","pub")
for field in ("retained_policy","work_fuel","deadline_us"): f=replace_once(f,"pub "+field+":",field+":")
f=replace_once(f,"pub struct IssuedShardRetainedRecipient<'a>{pub original:","pub struct IssuedShardRetainedRecipient<'a>{original:")
f=replace_once(f,"impl IssuedShardTurn{","impl IssuedShardTurn{\n pub fn retained_policy(&self)->semio_framework_value::RetainedCloneGrant{self.retained_policy}\n pub fn work_fuel(&self)->u64{self.work_fuel}\n pub fn deadline_us(&self)->u64{self.deadline_us}\n")
put(frame,f)
control=base/"🎬️shard-loop-frame-turns-and-job-control/🦀️.rs";c=read(control)
old="self.identities.get_mut(&allocation).expect(\"registered actor owns original identity\").admit_actor_original(&self.runtime,instance,&mut original.input,turn_budget,turn_budget.retained_policy).await"
admit_new="original.admit_actor(self.identities.get_mut(&allocation).expect(\"registered actor owns original identity\"),&self.runtime,instance,turn_budget,turn_budget.retained_policy).await"
c=replace_once(c,old,admit_new).replace("original.input.","original.")
c=c.replace("original.receive_guest_spent(checked,progress,source_work,ActorGuestPhase::Dispatched)","original.receive_dispatched(checked,progress,source_work)")
c=replace_once(c,"original.range_copy = copy;\n                    original.range_copy_receipt = receipt;\n                    *original.range_packet = Some(packet);","original.retain_copy_failure(copy, receipt, packet);")
c=replace_once(c,"original.range_copy_receipt = receipt;\n                    *original.range_packet = Some(packet);","original.retain_copy_receipt_failure(receipt, packet);")
c=c.replace("*original.range_wire = Some(wire);\n                    *original.range_packet = Some(packet);","original.retain_wire_failure(wire, packet);")
c=c.replace("turn.retained_policy","turn.retained_policy()").replace("?.retained_policy,self.granted_budgets","?.retained_policy(),self.granted_budgets").replace(".unwrap().work_fuel,",".unwrap().work_fuel(),").replace(".unwrap().deadline_us).await",".unwrap().deadline_us()).await")
put(control,c)
construction=base/"🏗️shard-loop-construction-and-replay-drive/🦀️.rs";c=read(construction).replace("turn.retained_policy","turn.retained_policy()").replace("turn.work_fuel","turn.work_fuel()").replace("turn.deadline_us","turn.deadline_us()");put(construction,c)
oldman=base/"📦️packages/🦀️rust/Cargo.toml";s=read(oldman);s=replace_once(s,"testkit = [\"semio-plugin-host-guest-runtime/testkit\", \"semio-plugin-host-process-transport/testkit\"]","testkit = [\"semio-plugin-host-guest-runtime/testkit\", \"semio-plugin-host-process-transport/testkit\", \"semio-plugin-host-shard-custody/testkit\"]")
newman=new/"📦️packages/🦀️rust/Cargo.toml";reldep=os.path.relpath(root/newman.parent,root/oldman.parent);s=replace_once(s,"[dependencies]\n","[dependencies]\nsemio-plugin-host-shard-custody = { path = \""+reldep+"\" }\n");s=replace_once(s,"[dev-dependencies]\n","[dev-dependencies]\nsemio-plugin-host-shard-custody = { path = \""+reldep+"\", features = [\"testkit\"] }\n");put(oldman,s)
workspace=Path("Cargo.toml");s=read(workspace);old="    \""+str(base/"📦️packages/🦀️rust")+"\",\n";s=replace_once(s,old,old+"    \""+str(newman.parent)+"\",\n");put(workspace,s)
relative=lambda target:os.path.relpath(root/target,root/newman.parent)
fw=Path("🧰️framework");deps={"semio-framework-value":fw/"🔨️modules/🌱️value/📦️packages/🦀️rust","semio-framework":fw/"📦️packages/🦀️rust","semio-ui-runtime":fw/"🔨️modules/🖱️ui/🧠️runtime/📦️packages/🦀️rust","semio-os-vcs":fw/"🛍️products/💻️os/🔨️modules/🌿️vcs/📦️packages/🦀️rust","semio-plugin-host-guest-runtime":base.parent/"🎭️guest-runtime/📦️packages/🦀️rust"}
m="[package]\nname = \"semio-plugin-host-shard-custody\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version.workspace = true\nworkspace = \""+relative(Path("."))+"\"\n\n[package.metadata.semio]\nrole = \"library\"\n\n[lints]\nworkspace = true\n\n[lib]\npath = \"../../🦀️.rs\"\ndoctest = false\n\n[features]\ntestkit = [\"semio-plugin-host-guest-runtime/testkit\"]\n\n[dependencies]\n"
for name,path in deps.items():m+=name+" = { path = \""+relative(path)+"\" }\n"
for name in ("semio-framework-actor","semio-framework-job","semio-os-services","semio-plugin-guest-contract"):m+=name+" = { workspace = true }\n"
m+="semio-framework-async = { workspace = true, features = [\"entrypoint\"] }\nserde_json = \"1.0.140\"\n\n[dev-dependencies]\nsemio-framework-trace = { workspace = true }\n";put(newman,m)
lock=Path("Cargo.lock");s=read(lock);start=s.index("name = \"semio-plugin-host-shard\"\n");end=s.index("\n[[package]]",start);section=s[start:end];section=replace_once(section," \"semio-plugin-host-process-transport\",\n"," \"semio-plugin-host-process-transport\",\n \"semio-plugin-host-shard-custody\",\n");s=s[:start]+section+s[end:]
newlock="\n[[package]]\nname = \"semio-plugin-host-shard-custody\"\nversion = \"0.1.0\"\ndependencies = [\n \"semio-framework\",\n \"semio-framework-actor\",\n \"semio-framework-async\",\n \"semio-framework-job\",\n \"semio-framework-trace\",\n \"semio-framework-value\",\n \"semio-os-services\",\n \"semio-os-vcs\",\n \"semio-plugin-guest-contract\",\n \"semio-plugin-host-guest-runtime\",\n \"semio-ui-runtime\",\n \"serde_json\",\n]\n"
end=s.index("\n[[package]]",start);s=s[:end]+newlock+s[end:];put(lock,s)
stage=ticket/"🗑️generated/shard-custody-extraction";stage.mkdir(parents=True,exist_ok=True);patch="";manifest=[]
for path,(before,after) in changes.items():
 patch+="".join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+str(path) if before else "/dev/null",tofile="b/"+str(path)))
 manifest.append({"path":str(path),"preimage":hashlib.sha256(before.encode()).hexdigest() if before else None,"postimage":hashlib.sha256(after.encode()).hexdigest()})
(stage/"changes.patch").write_text(patch);(stage/"manifest.json").write_text(json.dumps({"files":manifest},ensure_ascii=False,indent=2)+"\n");print("staged",len(changes))
