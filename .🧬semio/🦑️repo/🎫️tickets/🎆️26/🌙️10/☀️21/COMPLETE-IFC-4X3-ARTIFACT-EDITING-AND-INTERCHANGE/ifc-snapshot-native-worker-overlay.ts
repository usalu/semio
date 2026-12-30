/** 🧪 Virtual-only bounded native snapshot batch transport. */
import assert from "node:assert/strict";import {readFileSync} from "node:fs";
const once=(source:string,old:string,next:string)=>{assert.equal(source.split(old).length,2,old);return source.replace(old,()=>next)};
export function editionSource(source:string):string{
 source=once(source,'  | { kind: "ifc4x3-preview"; source: string }','  | { kind: "ifc4x3-preview"; source: string }\n  | { kind: "ifc4x3-ack"; sequence: number }');
 source=once(source,'  | { kind: "ifc4x3-error"; message: string; code?: string; offset?: number }',`  | {kind:"ifc4x3-header";header:IfcSnapshot["header"];count:number;batches:number}
  | {kind:"ifc4x3-batch";sequence:number;start:number;entities:IfcSnapshot["entities"]}
  | {kind:"ifc4x3-complete";geometry:IfcExchangeOutcome<IfcTriangleMesh[]>}
  | { kind: "ifc4x3-error"; message: string; code?: string; offset?: number }`);
 const start=source.indexOf('export async function readIfc4x3WorkerPreview'),end=source.indexOf('async function detectIfcEditionWorker',start);assert.ok(start>=0&&end>start);const before=source.slice(0,start),after=source.slice(end);source=source.slice(start,end);
 source=once(source,'  let done=false,ready=false;\n  const dispose=()=>{control.signal?.removeEventListener("abort",cancel);worker.onmessage=null;worker.onerror=null;worker.onmessageerror=null;worker.terminate();};',`  let done=false,ready=false;
  const defineEntity=Object.defineProperty,isArray=Array.isArray;
  let snapshot:IfcSnapshot|undefined,expectedCount=-1,expectedBatches=-1,sequence=0;
  const ack=(sequence:number)=>worker.postMessage({kind:"ifc4x3-ack",sequence} satisfies EditionRequest);
  const dispose=()=>{control.signal?.removeEventListener("abort",cancel);worker.onmessage=null;worker.onerror=null;worker.onmessageerror=null;worker.terminate();};`);
 const a='   if(data.kind==="ifc4x3-error"){';const b=`   if(data.kind==="ifc4x3-header"){
    if(snapshot||!data.header||!Number.isSafeInteger(data.count)||data.count<0||data.count>1_000_000||!Number.isSafeInteger(data.batches)||data.batches<0||data.batches>data.count){fail(new Error("Invalid IFC preview header"));return;}
    snapshot={schema:"stdio.ifc",header:data.header,entities:[]};expectedCount=data.count;expectedBatches=data.batches;
    try{control.signal?.throwIfAborted();ack(-1);}catch(failure){fail(failure)}return;
   }
   if(data.kind==="ifc4x3-batch"){
    if(!snapshot||data.sequence!==sequence||sequence>=expectedBatches||data.start!==snapshot.entities.length||!isArray(data.entities)||!data.entities.length||snapshot.entities.length+data.entities.length>expectedCount){fail(new Error("Invalid IFC preview batch"));return;}
    try{control.signal?.throwIfAborted();for(let i=0;i<data.entities.length;i++)defineEntity(snapshot.entities,snapshot.entities.length,{value:data.entities[i],writable:true,enumerable:true,configurable:true});control.progress?.({phase:"snapshot-transfer",completed:snapshot.entities.length,total:expectedCount});control.signal?.throwIfAborted();ack(sequence++);}catch(failure){fail(failure)}return;
   }
   if(data.kind==="ifc4x3-complete"){
    if(!snapshot||sequence!==expectedBatches||snapshot.entities.length!==expectedCount||!data.geometry||!["lossless","geometry","partial","unsupported"].includes(data.geometry.fidelity)||!Array.isArray(data.geometry.diagnostics)||(data.geometry.artifact!==undefined&&!Array.isArray(data.geometry.artifact))){fail(new Error("Invalid IFC preview completion"));return;}
    try{control.signal?.throwIfAborted();}catch(failure){fail(failure);return;}done=true;dispose();resolve({snapshot,geometry:data.geometry});return;
   }
`+a;source=once(source,a,b);source=once(source,'   if(data.kind!=="ifc4x3-preview"||!data.snapshot','   if(data.kind!=="ifc4x3-preview"||snapshot||!data.snapshot');return before+source+after
}
export function workerSource(source:string,small=false,inline=true):string{
 const raw=readFileSync(new URL("./ifc-snapshot-native-batches.ts",import.meta.url),"utf8").replaceAll("export class SnapshotBatchFallback","class SnapshotBatchFallback").replaceAll("export async function planSnapshotBatches","async function planSnapshotBatches").replaceAll(/\bBudget\b/g,"SnapshotBudget");
 if(!inline)source='import {planSnapshotBatches,SnapshotBatchFallback} from "./preview-batches.ts";\n'+source;
 source=once(source,'const worker = globalThis as unknown as {',(inline?raw+'\n':'')+'let snapshotAck:{sequence:number;resolve:()=>void}|undefined;\nconst worker = globalThis as unknown as {');
 source=once(source,'worker.onmessage = async ({ data }) => {\n  if (busy) {',`worker.onmessage = async ({ data }) => {
  if(data.kind==="ifc4x3-ack") {if(snapshotAck&&data.sequence===snapshotAck.sequence){const resolve=snapshotAck.resolve;snapshotAck=undefined;resolve();}return;}
  if (busy) {`);
 return once(source,'        worker.postMessage({kind:"ifc4x3-preview",...result});',`        let plan:Awaited<ReturnType<typeof planSnapshotBatches>>;
        try{plan=await planSnapshotBatches(result.snapshot,{nodes:${small?1:32768},edges:65536,chars:400000},{related:result.geometry,yieldControl:()=>hostContinuations.yieldContinuation()});}
        catch(failure){if(failure instanceof SnapshotBatchFallback){worker.postMessage({kind:"ifc4x3-preview",...result});return;}throw failure;}
        const send=async(message:EditionMessage,sequence:number)=>{const wait=new Promise<void>(resolve=>{snapshotAck={sequence,resolve}});worker.postMessage(message);await wait};
        await send({kind:"ifc4x3-header",header:result.snapshot.header,count:result.snapshot.entities.length,batches:plan.batches.length},-1);
        for(let sequence=0;sequence<plan.batches.length;sequence++){const [start,end]=plan.batches[sequence]!;await send({kind:"ifc4x3-batch",sequence,start,entities:result.snapshot.entities.slice(start,end)},sequence);}
        worker.postMessage({kind:"ifc4x3-complete",geometry:result.geometry});`)
}

export const workerImportSource=(source:string,small=false):string=>workerSource(source,small,false);
