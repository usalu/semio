import {ifcSourceIdentity} from "./source-identity.ts";
import {planSnapshotBatches,SnapshotBatchFallback} from "./preview-batches.ts";
import {IfcStepError} from "../🚪️io/control.ts";
import { hostContinuations } from "@semio-tech/framework-async/continuation";
import { detectIfcEdition, probeIfcEdition, ifcEditionFailureReason } from "./edition.ts";
import { IfcUtf8Error } from "../🚪️io/control.ts";
import type { EditionMessage } from "./edition.ts";
import { progress, resetProgress, worker } from "./edition-worker-channel.ts";

let snapshotAck:{sequence:number;resolve:()=>void}|undefined;
let busy = false;

worker.onmessage = async ({ data }) => {
  if(!data||typeof data!=="object"||Array.isArray(data)||typeof data.kind!=="string"){
    worker.postMessage({kind:"error",message:"ifc.worker.input"});
    return;
  }
  if(data.kind==="ifc4x3-ack") {if(snapshotAck&&data.sequence===snapshotAck.sequence){const resolve=snapshotAck.resolve;snapshotAck=undefined;resolve();}return;}
  if (busy) {
    worker.postMessage({ kind: "error", message: "An IFC worker request is already active" });
    return;
  }
  busy = true;
  try {
    resetProgress();
    if (data.kind === "detect-ready") { worker.postMessage({ kind: "detect-ready" }); return; }
    if (data.kind === "detect") {
      try {
        let lastHeader = -Infinity;
        const edition = await probeIfcEdition(data.source, text => detectIfcEdition(text, (work,budget) => {
          const now=performance.now(); if(now-lastHeader>=75){lastHeader=now;worker.postMessage({kind:"progress",phase:"edition-header",completed:work,total:budget});} return true;
        }), {progress:(completed,total)=>progress("edition-detect",completed,total)});
        worker.postMessage({kind:"detected",edition});
      } catch (failure) {
        const detail=failure instanceof Error?failure.message:String(failure);
        const reason=ifcEditionFailureReason(failure);
        worker.postMessage({kind:"detect-error",reason,detail});
      }
      return;
    }
    if(data.kind==="ifc4x3-preview"){
      try{
        const {readIfc4x3StepWorkerPreview}=await import("../🚪️io/geometry.ts");
        const source=data.source,result=await readIfc4x3StepWorkerPreview(source),sourceIdentity=data.sourceIdentity?await ifcSourceIdentity(source):undefined;
        progress("snapshot-planning",0,0);
        let plan:Awaited<ReturnType<typeof planSnapshotBatches>>;
        try{plan=await planSnapshotBatches(result.snapshot,{nodes:32768,edges:65536,chars:400000},{related:result.geometry,yieldControl:visited=>{progress("snapshot-planning",visited,0);return hostContinuations.yieldContinuation();}});}
        catch(failure){if(failure instanceof SnapshotBatchFallback){worker.postMessage({kind:"ifc4x3-preview",...result,...sourceIdentity?{sourceIdentity}:{}});return;}throw failure;}
        const send=async(message:EditionMessage,sequence:number)=>{const wait=new Promise<void>(resolve=>{snapshotAck={sequence,resolve}});worker.postMessage(message);await wait};
        await send({kind:"ifc4x3-header",header:result.snapshot.header,count:result.snapshot.entities.length,batches:plan.batches.length},-1);
        for(let sequence=0;sequence<plan.batches.length;sequence++){const [start,end]=plan.batches[sequence]!;await send({kind:"ifc4x3-batch",sequence,start,entities:result.snapshot.entities.slice(start,end)},sequence);}
        worker.postMessage({kind:"ifc4x3-complete",geometry:result.geometry,...sourceIdentity?{sourceIdentity}:{}});
      }catch(failure){
        worker.postMessage({kind:"ifc4x3-error",message:failure instanceof Error?failure.message:String(failure),
          ...(failure instanceof IfcStepError?{code:failure.code,offset:failure.offset}:{})});
      }
      return;
    }
    return await (await import("./edition-worker-earlier.ts")).handleEarlierEditionRequest(data);
  }
  catch (failure) { worker.postMessage({ kind: "error", message: failure instanceof Error ? failure.message : String(failure), ...(failure instanceof IfcUtf8Error ? {encoding:true} : {}) }); }
  finally { busy = false; }
};
