import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
const ticket=dirname(fileURLToPath(import.meta.url));
let script=await Bun.file(join(ticket,'test-draw-flow-cancel-candidate.mjs')).text();
function replace(old, next){if(script.split(old).length!==2)throw new Error('fixture anchor '+old);script=script.replace(old,next)}
replace('const ticket=dirname(fileURLToPath(import.meta.url));',`const ticket=${JSON.stringify(ticket)};`);
replace('const work=join(generated,"rf-cancel");','const work=join(generated,"rf-cancel-token");');
replace('if(process.env.DRAW_FLOW_CURRENT_CURSOR===',`const overlay=await Bun.file(join(ticket,"draw-cancel-marker.DRAFT.patch")).text();
for(const record of overlay.split(/^--- /m).slice(1)){
 const lines=record.split("\\n"),path=lines[0],name=path.includes("draw-reserved-native-receipt.rs")?"receipt.rs":path.includes("draw-reserved-blob-flow.rs")?"blob_flow.rs":null;if(!name)throw Error("unknown marker file");let original=files.get(name);
 for(const hunk of lines.slice(2).join("\\n").split(/^@@ [^\\n]*\\n/m).slice(1)){
  const rows=hunk.split("\\n").filter(line=>line.startsWith(" ")||line.startsWith("-")||line.startsWith("+"));
  const before=rows.filter(line=>!line.startsWith("+")).map(line=>line.slice(1)).join("\\n"),after=rows.filter(line=>!line.startsWith("-")).map(line=>line.slice(1)).join("\\n");
  if(original.split(before).length!==2)throw Error("marker anchor "+name);original=original.replace(before,after);
 }files.set(name,original);
}
if(process.env.DRAW_FLOW_CURRENT_CURSOR===`);
replace('pub use semio_plugin_actor_host::requests::SharedRequestReceiver; pub type ReservedBlobPageExchange=exchange::PageExchange<SharedRequestReceiver>;', 'pub use semio_plugin_actor_host::requests::{SharedRequestReceiver,RequestCancellationIdentity}; pub type ReservedBlobPageExchange=exchange::PageExchange<SharedRequestReceiver,RequestCancellationIdentity>;');
replace('await Bun.file(join(ticket,"draw-reserved-flow-cancel-native.rs")).text(),','(await Bun.file(join(ticket,"draw-reserved-flow-cancel-native.rs")).text()).replace("        let mut cancellation=semio_plugin_actor_host::requests::DrainedRequestCancellation::new();\\n","").replace("host.cancel_retained_step(&mut cancellation,effect)","Ok::<_,semio_framework_value::ValueError>(port.actor_cancel_step(|cancel|host.cancel_retained_step(&cancel.identity,&mut cancel.drained,effect)).transpose()?.unwrap_or(semio_framework_value::RetainedCloneStep::Progress(Default::default())))").replace("        assert!(cancellation.terminal_is_empty());\\n", ""),');
replace('  ...[["archive_root_index","archive-root-index.rs"],["archive_root_visit","archive-root-visit.rs"],["root_visitor_test","archive-root-visit-native.rs"]].map(\n    ([name,path])=>"#[path = "+JSON.stringify(join(ticket,path))+"] mod "+name+";",\n  ),\n','');
replace('crate==="semio_plugin_actor_host"?join(ticket,"🗑️generated/ag-cancel-inert/libsemio_plugin_actor_host.rlib"):join(linked,"lib"+crate+".rlib")','crate==="semio_plugin_actor_host"?join(ticket,"🗑️generated/ag-cancel-queued/libsemio_plugin_actor_host.rlib"):crate==="semio_plugin_original_job_ownership"?join(ticket,"🗑️generated/cancel-token-linked/libsemio_plugin_original_job_ownership.rlib"):join(linked,"lib"+crate+".rlib")');
await Bun.write(join(ticket,'🗑️generated/draw-flow-token-fixture.mjs'),script);
