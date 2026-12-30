import "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🟦️.ts";
import { setBindings, setFrameTurns, setLifecycle } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🧵️state/🟦️.ts";
const id="fixture-extension"; let pending=false, running=false, version="";
const door=globalThis as any;
async function pump(){
 if(running)return;running=true;
 try { while(pending) {
  pending=false; const roster=await (await fetch("/fixture-store")).json();
  door.semioWgpuSyncExtensionRecords(JSON.stringify(roster));
  const record=roster.extensions.find((row:any)=>row.extensionId===id);
  if(!record || record.version===version)continue;
  const lease=await door.semioWgpuPrepareStoreDelta("watch-proof",JSON.stringify([id]),JSON.stringify(["space",...(version?[id]:[])]),"[]");
  const fresh=await (await fetch("/fixture-store")).json();
  door.semioWgpuSyncExtensionRecords(JSON.stringify(fresh));
  if(JSON.stringify(roster)!==JSON.stringify(fresh)){lease.cancel();pending=true;continue;}
  lease.commit([id],[]);version=JSON.parse(lease.bridges[0].manifest()).version;
  postMessage({kind:"adopted",version});
 }} catch(error){postMessage({kind:"failure",error:String(error)});} finally {running=false;if(pending)void pump();}
}
setLifecycle(1);
setBindings({semioWgpuHostExtensionStoreChanged(){pending=true;postMessage({kind:"wake"});}} as never);
setFrameTurns({requestRuntimeWake(){void pump();}} as never);
