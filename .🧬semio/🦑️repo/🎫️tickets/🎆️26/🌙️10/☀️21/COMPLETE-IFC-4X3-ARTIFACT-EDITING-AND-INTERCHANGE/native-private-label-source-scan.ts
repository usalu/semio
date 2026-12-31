/** 🔬 Ticket-only fixed donor using the existing STEP source-slot scanner. */
import type {IfcValue} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import {inspectIfc4x3Source} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/source-edits.ts";

type Control={signal:AbortSignal;yieldControl:()=>Promise<void>;progress:(phase:string,completed:number,total:number)=>void};

/** 🧾 Refuses when current label differs from its original authored token or its unit is present. */
export async function snapshotPrivateLabelSourceV1(source:string,property:bigint,value:string,control:Control,assertCurrent:()=>void):Promise<string>{
 control.signal.throwIfAborted();
 if(typeof source!=="string"||source.length>4*1024*1024)throw Error("ifc.label.source-limit");
 const check=()=>{control.signal.throwIfAborted();assertCurrent()};
 check();
 const nominal:IfcValue={kind:"typedValue" as const,value:{name:"IFCLABEL",items:[{kind:"string" as const,value}]}},unit:IfcValue={kind:"unset" as const};
 const plan={entities:new Map([[property,new Map<number,IfcValue>([[2,nominal],[3,unit]])]]),typedPropertySlots:new Map([[property,new Set([2])]])};
 const io={signal:control.signal,progress:(event:{phase:string;completed:number;total:number})=>{check();control.progress(event.phase,event.completed,event.total)}};
 const changes=await inspectIfc4x3Source(source,plan,io);check();
 if(!changes||changes.length!==0)throw Error("ifc.label.source-changed");
 const spans=await inspectIfc4x3Source(source,plan,io,undefined,true);check();
 if(!spans||spans.length!==2)throw Error("ifc.label.source");
 const raw=source.slice(spans[0]!.start,spans[0]!.end),unitRaw=source.slice(spans[1]!.start,spans[1]!.end);
 if(unitRaw!=="$"||!raw||raw.length>8192||new TextEncoder().encode(raw).length>8192)throw Error("ifc.label.source");
 return raw;
}
