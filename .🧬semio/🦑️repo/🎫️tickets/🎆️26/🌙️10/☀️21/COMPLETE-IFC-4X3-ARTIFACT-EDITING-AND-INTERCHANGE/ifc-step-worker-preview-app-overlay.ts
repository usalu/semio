/** 🎛️ Connects raw IFC4.3 opens to the isolated worker with the established local fallback. */
import assert from "node:assert/strict";
import {appSource} from "./ifc-step-geometry-ownership-overlay.ts";

const replace=(source:string,anchor:string,result:string)=>{
  assert.equal(source.split(anchor).length,2,anchor);
  return source.replace(anchor,()=>result);
};

export function workerPreviewAppSource(source:string):string {
  const virtual=appSource(source);
  const local=replace(virtual,
    "extractIfc4x3Triangles, readIfc4x3StepGeometry, type IfcExchangeDiagnostic",
    "extractIfc4x3Triangles, type IfcExchangeDiagnostic");
  const imported=replace(local,
    "IfcWorkerUnavailableError, EditionSession, isIfcEdition, type EditionChange",
    "IfcWorkerUnavailableError, EditionSession, isIfcEdition, readIfc4x3WorkerPreview, type EditionChange");
  return replace(imported,`    const prepared=draft?undefined:await readIfc4x3StepGeometry(text,{
      ...control,progress:event=>{
        if(!projecting&&event.phase==="native-shape"){projecting=true;setStatus("preview");}
        control.progress?.(projecting?{...event,phase:"prototype-geometry"}:event);
      },
    });`,`    const prepared=draft?undefined:await readIfc4x3WorkerPreview(text,{
      ...control,progress:event=>{
        if(!projecting&&event.phase==="native-shape"){projecting=true;setStatus("preview");}
        control.progress?.(projecting?{...event,phase:"prototype-geometry"}:event);
      },
    }).catch(error=>{
      if(!(error instanceof IfcWorkerUnavailableError))throw error;
      control.signal.throwIfAborted();
      return undefined;
    });`);
}
