/** 🧪 Diagnostic-only concurrent page parse and geometry-only worker result. */
import assert from "node:assert/strict";
const once=(text:string,old:string,next:string)=>{assert.equal(text.split(old).length,2,old);return text.replace(old,()=>next)};
export function diagnosticEdition(input:string):string {
 input=once(input,'{ kind: "ifc4x3-preview"; snapshot: IfcSnapshot; geometry: IfcExchangeOutcome<IfcTriangleMesh[]> }','{ kind: "ifc4x3-preview"; geometry: IfcExchangeOutcome<IfcTriangleMesh[]> }');
 input=once(input,'Promise<{snapshot:IfcSnapshot;geometry:IfcExchangeOutcome<IfcTriangleMesh[]>}>','Promise<{geometry:IfcExchangeOutcome<IfcTriangleMesh[]>}>');
 input=once(input,'||!data.snapshot||data.snapshot.schema!=="stdio.ifc"||!data.snapshot.header||!Array.isArray(data.snapshot.entities)','');
 return once(input,'resolve({snapshot:data.snapshot,geometry:data.geometry});','resolve({geometry:data.geometry});');
}
export function diagnosticWorker(input:string):string {
 return once(input,'worker.postMessage({kind:"ifc4x3-preview",...result});','worker.postMessage({kind:"ifc4x3-preview",geometry:result.geometry});');
}
export function diagnosticApp(input:string):string {
 const old=`    let projecting=false;
    const prepared=draft?undefined:await readIfc4x3WorkerPreview(text,{
      ...control,progress:event=>{
        if(!projecting&&event.phase==="native-shape"){projecting=true;setStatus("preview");}
        control.progress?.(projecting?{...event,phase:"prototype-geometry"}:event);
      },
    }).catch(error=>{
      if(!(error instanceof IfcWorkerUnavailableError))throw error;
      control.signal.throwIfAborted();
      return undefined;
    });
    const initial=prepared?.snapshot??await parseIfc4x3Step(text,control);`;
 const next=`    const combined=new AbortController();
    const relayAbort=()=>combined.abort(control.signal.reason);
    control.signal.addEventListener("abort",relayAbort,{once:true});
    let parsed=false,lastWorkerProgress:Parameters<NonNullable<IfcIoControl["progress"]>>[0]|undefined;
    const pageParse=parseIfc4x3Step(text,{...control,signal:combined.signal}).then(snapshot=>{
      combined.signal.throwIfAborted();parsed=true;setStatus("preview");
      if(lastWorkerProgress)control.progress?.({...lastWorkerProgress,phase:"prototype-geometry"});
      return snapshot;
    });
    const workerPreview=draft?Promise.resolve(undefined):readIfc4x3WorkerPreview(text,{
      signal:combined.signal,progress:event=>{
        if(!parsed)lastWorkerProgress=event;
        else control.progress?.({...event,phase:"prototype-geometry"});
      },
    }).catch(error=>{
      if(!(error instanceof IfcWorkerUnavailableError))throw error;
      combined.signal.throwIfAborted();
      return undefined;
    });
    let initial:IfcSnapshot,prepared:Awaited<typeof workerPreview>;
    try{[initial,prepared]=await Promise.all([pageParse,workerPreview]);}
    catch(failure){combined.abort(failure);await Promise.allSettled([pageParse,workerPreview]);throw failure;}
    finally{control.signal.removeEventListener("abort",relayAbort);}`;
 return once(input,old,next);
}
