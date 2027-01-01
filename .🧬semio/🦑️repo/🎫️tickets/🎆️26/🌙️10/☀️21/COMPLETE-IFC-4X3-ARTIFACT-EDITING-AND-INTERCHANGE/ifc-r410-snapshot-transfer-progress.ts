/** 📦 Exposes measured IFC snapshot preparation and transfer through the existing import status. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,guardedEditionWorkerUpdates} from "./ifc-r409-guarded-edition-worker.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const root=resolve(dirname(planar),"../../🧪️prototype");
const app=resolve(root,"app.ts"),worker=resolve(root,"edition-worker.ts"),planner=resolve(root,"preview-batches.ts");
const earlier=resolve(root,"edition-worker-earlier.ts");
const pins=new Map([
 [app,"561eeb2e952dae75d7fbbe589d97ea5609603bbca65a24139b8f15451ee21d24"],
 [worker,"b4cee0f95284df6bef664bcfd4f21ef104b4d19351fd6c208550f53ea2a962e6"],
 [planner,"867e8f7a67e39cb1577e821ce61b73ed6813527a324c3862e909c0fe3850debc"],
]);
const earlierPin="3239cff074e47fe991568e837cb3f1bc3a7a5de4804dc8d40549e79e89013523";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function replace(text:string,anchor:string,result:string){
 assert.equal(text.split(anchor).length,2,anchor);
 return text.replace(anchor,()=>result);
}

/** 🚚 Tracks real packing work and preserves the exact entity count during transfer. */
export async function snapshotTransferProgressUpdates(){
 const liveWorker=await Bun.file(worker).text();
 let base=new Map<string,string>();
 if(hash(liveWorker)!==pins.get(worker)){
  const predecessor=await guardedEditionWorkerUpdates();
  base=new Map([...predecessor.base,...predecessor.delta]);
 }
 assert.equal(hash(base.get(earlier)??await Bun.file(earlier).text()),earlierPin);
 const read=async(file:string)=>{
  const text=base.get(file)??await Bun.file(file).text();
  assert.equal(hash(text),pins.get(file),file);
  return text;
 };
 let main=await read(app);
 main=replace(main,'buildingGeometry: "Building IFC geometry",','buildingGeometry: "Building IFC geometry", snapshotPlanning: "Preparing IFC model for transfer", snapshotTransfer: "Receiving IFC model",');
 main=replace(main,'buildingGeometry: "IFC-Geometrie wird erstellt",','buildingGeometry: "IFC-Geometrie wird erstellt", snapshotPlanning: "IFC-Modell wird für die Übertragung vorbereitet", snapshotTransfer: "IFC-Modell wird übertragen",');
 main=replace(main,'    const label = kind === "opening" && phase === "prototype-geometry" ? "buildingGeometry" :',
  '    const label = kind === "opening" && phase === "snapshot-planning" ? "snapshotPlanning" :\n      kind === "opening" && phase === "snapshot-transfer" ? "snapshotTransfer" :\n      kind === "opening" && phase === "prototype-geometry" ? "buildingGeometry" :');
 main=replace(main,'        control.progress?.(projecting?{...event,phase:"prototype-geometry"}:event);',
  '        const transferring=event.phase==="snapshot-planning"||event.phase==="snapshot-transfer";\n        control.progress?.(projecting&&!transferring?{...event,phase:"prototype-geometry"}:event);');
 let boot=await read(worker);
 boot=replace(boot,'        let plan:Awaited<ReturnType<typeof planSnapshotBatches>>;',
  '        progress("snapshot-planning",0,0);\n        let plan:Awaited<ReturnType<typeof planSnapshotBatches>>;');
 boot=replace(boot,'{related:result.geometry,yieldControl:()=>hostContinuations.yieldContinuation()}',
  '{related:result.geometry,yieldControl:visited=>{progress("snapshot-planning",visited,0);return hostContinuations.yieldContinuation();}}');
 let prep=await read(planner);
 prep=replace(prep,'yieldControl?:()=>Promise<void>','yieldControl?:(visited:number)=>Promise<void>');
 prep=replace(prep,'return control.yieldControl().then(', 'return control.yieldControl(visited).then(');
 return {base,delta:new Map([[app,main],[worker,boot],[planner,prep]])};
}

if(import.meta.main){
 const {base,delta}=await snapshotTransferProgressUpdates();
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-snapshot-transfer-progress",updates:new Map([...base,...delta]),
  plan:[...delta].map(([file,text])=>({file:relative(process.cwd(),file),before:pins.get(file)!,
   after:hash(text),bytes:Buffer.byteLength(text)})),planFile:"ifc-standalone-r410-plan.json"});
}
