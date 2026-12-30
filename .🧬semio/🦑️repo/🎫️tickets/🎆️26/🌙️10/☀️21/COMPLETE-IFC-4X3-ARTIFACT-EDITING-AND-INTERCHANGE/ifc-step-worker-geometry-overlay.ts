/** 🛂 Geometry closure for the isolated IFC STEP worker. */
import assert from "node:assert/strict";
import {geometrySource} from "./ifc-step-geometry-ownership-overlay.ts";

const replace=(source:string,anchor:string,result:string)=>{
  assert.equal(source.split(anchor).length,2,anchor);
  return source.replace(anchor,()=>result);
};

export function workerGeometrySource(source:string):string {
  const virtual=geometrySource(source);
  const old=`  /** 📥 Reads native STEP and completes all mesh work before publishing its privately parsed graph. */
  static async readStep(source:string, input:IfcGeometryControl={}):Promise<{snapshot:IfcSnapshot;geometry:IfcExchangeOutcome<IfcTriangleMesh[]>}> {
    if(typeof source!=="string")throw new IfcStepError("step.input","Native STEP text is required");
    const captured=captureIfcGeometryControl(input);`;
  const isolated=`  /** 📥 Reads native STEP inside the owning worker, with progress sent across the message boundary. */
  static async readWorkerStep(source:string):Promise<{snapshot:IfcSnapshot;geometry:IfcExchangeOutcome<IfcTriangleMesh[]>}> {
    if(typeof source!=="string")throw new IfcStepError("step.input","Native STEP text is required");
    const worker=globalThis as unknown as {
      WorkerGlobalScope?:new (...args:never[])=>object;
      postMessage?:(message:{kind:"progress";phase:string;completed:number;total:number})=>void;
    };
    if(!worker.WorkerGlobalScope||!(worker instanceof worker.WorkerGlobalScope)||typeof worker.postMessage!=="function"){
      throw new IfcStepError("io.worker","An IFC STEP worker is required");
    }
    const post=worker.postMessage.bind(worker);
    let latest=-Infinity,admitted=false;
    const progress:NonNullable<IfcIoControl["progress"]>=event=>{
      const phase=event.phase,now=performance.now(),entering=!admitted&&phase==="native-shape";
      if(!entering&&now-latest<50)return;
      if(entering)admitted=true;
      latest=now;
      post({kind:"progress",phase,completed:event.completed,total:event.total});
    };
    const captured=captureIfcGeometryControl({progress});`;
  return replace(replace(virtual,old,isolated),
    "export const readIfc4x3StepGeometry=IfcGeometryGraph.readStep;",
    "export const readIfc4x3StepWorkerPreview=IfcGeometryGraph.readWorkerStep;");
}
