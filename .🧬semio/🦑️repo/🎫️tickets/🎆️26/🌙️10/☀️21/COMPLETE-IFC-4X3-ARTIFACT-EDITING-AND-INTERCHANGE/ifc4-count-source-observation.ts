import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),proto=resolve(root,"🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const {inspectIfc4x3Source}=await import(proto+"/source-edits.ts"),{ifcReal}=await import(resolve(root,"🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-values.ts")),{parseCountNumber}=await import(resolve(root,"🔎️details/✏️edit/count_number.ts"));
export async function inspectCountSource(source:string,property:bigint,revision:string,current:()=>string,signal:AbortSignal,progress:(completed:number,total:number)=>void=()=>{}){
 if(!revision||property<=0n||source.length>64*1024*1024)throw Error("count.source.input");
 const check=()=>{signal.throwIfAborted();if(current()!==revision)throw Error("count.source.stale")};check();
 const sentinel={kind:"typedValue" as const,value:{name:"IFCCOUNTMEASURE",items:[ifcReal(-1)]}};
 const found=await inspectIfc4x3Source(source,{entities:new Map([[property,new Map([[2,sentinel]])]]),typedPropertySlots:new Map([[property,new Set([2])]])},{signal,progress:event=>{check();progress(event.completed,event.total);check()}},undefined,true);check();
 if(!found||found.length!==1)throw Error("count.source.slot");
 const span=found[0]!,raw=source.slice(span.start,span.end),match=/^IFCCOUNTMEASURE\s*\(\s*([+0-9.eE-]+)\s*\)$/i.exec(raw);
 if(!match)throw Error("count.source.type");const parsed=parseCountNumber(match[1]!);check();return {revision,property,raw,token:parsed.token,start:span.start,end:span.end};
}
