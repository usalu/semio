/** 🧩 Narrow virtual app adapter for the matching IFC2X3 session only. */
import {createHash} from "node:crypto";
const anchor='  canEditReportedQuantity:model?.source.edition==="IFC2X3",';
const splice=`  heldLabel:model?.source.edition==="IFC2X3"&&model.source.session===session?{
   capture:(revision,tuple,control)=>{const current=model;if(!current||current.source.edition!=="IFC2X3"||current.source.session!==session)throw Error("ifc.label.stale");return session.holdPrivateLabelDraftV1(revision,tuple,control)},
   recheck:(handle,control)=>{const current=model,revision=session.revision;if(!current||current.source.edition!=="IFC2X3"||current.source.session!==session||!revision)throw Error("ifc.label.stale");return session.recheckPrivateLabelDraftV1(handle,revision,control)},
   discard:handle=>session.discardPrivateLabelDraftV1(handle,{signal:AbortSignal.timeout(5000)}),
   apply:async(handle,revision,tuple,value,control)=>{
    const current=model;if(!current||current.source.edition!=="IFC2X3"||current.source.session!==session)throw Error("ifc.label.stale");
    const edit={kind:"setPrivateLabel" as const,...tuple,value};let entered=false,result:Extract<EditionChange,{kind:"property"}>|undefined,failure:unknown;
    await operate("applying",async owned=>{
     entered=true;const active=operation?.controller,cancel=()=>{if(operation?.controller===active)active?.abort(control.signal.reason)};
     control.signal.addEventListener("abort",cancel,{once:true});if(control.signal.aborted)cancel();
     try{const applied=await session.applyPrivateLabelDraftV1(handle,revision,value,owned);if(!("kind" in applied)||applied.kind!=="property")throw Error("ifc.label.stale");result=applied;if(!applied.unchanged)showEditionEdit(current,applied,edit)}
     catch(error){failure=error;throw error}finally{control.signal.removeEventListener("abort",cancel)}
    });
    if(!entered)throw Error("ifc.label.busy");if(failure!==undefined)throw failure;if(!result)throw Error("ifc.label.stale");return result;
   }
  }:undefined,
`;
/** 🔒 Refuse a changed app source or ambiguous insertion point. */
export function labelAppOverlayV1(base:string):string {
 const pins = [
  "f4bfb777a14cf3ec3614e6b440cba003dc7530e8e1dae2b108a3b9a4bb11b0f3",
  "5f60816d8951c4a83e4297f72a02bf66e901ff34406b4509580a0d852682c985",
 ];
 if (!pins.includes(createHash("sha256").update(base).digest("hex")) || base.split(anchor).length !== 2) throw Error("ifc.label.app-preimage");
 return base.replace(anchor,splice+anchor);
}
