import {resolve} from "node:path";

const ifc=resolve(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts");
const {parseIfc4x3Step}=await import(ifc);
export type Binding=Readonly<{spaceId:string;documentId:string;instanceId:string;windowId:string}>;
export type ProbeOwner=Readonly<{
 session:{page:object;context:object};
 signal:AbortSignal;
 binding:Binding;
 scope():Promise<Binding>;
 head():Promise<number|string|null>;
 localExport():Promise<Uint8Array>;
}>;
type Request={kind:"disabled"}|{kind:"seed"}|{kind:"observe";phase:"genesis"|"seed";previousHead?:number;name?:string};

/** 🔎 Observes a candidate checkpoint without minting seed authority. */
export async function inspectPreJoinSeed(request:Request,owner?:ProbeOwner){
 if(request.kind==="disabled")return {status:"disabled"} as const;
 if(request.kind==="seed")return {status:"unsupported",reason:"No owner-authorized seed subjourney or authoritative artifact readback exists"} as const;
 if(!owner)throw Error("Observation owner required");
 const {signal,session,binding}=owner,page=session.page,context=session.context;
 const check=()=>{signal.throwIfAborted();if(session.page!==page||session.context!==context)throw Error("Actor handle changed")};
 const same=(actual:Binding)=>Object.keys(binding).length===4&&(["spaceId","documentId","instanceId","windowId"] as const).every(k=>typeof binding[k]==="string"&&binding[k].length>0&&actual[k]===binding[k]);
 check();const before=await owner.head();check();
 if(typeof before!=="number"||!Number.isSafeInteger(before)||before<0)throw Error("Invalid Hub head observation");
 if(request.phase==="genesis"&&before!==0)throw Error("Genesis head is not zero");
 if(request.phase==="seed"&&(!Number.isSafeInteger(request.previousHead)||request.previousHead!<0||before<=request.previousHead!))throw Error("Seed head did not advance");
 if(!same(await owner.scope()))throw Error("Mounted scope changed");check();
 const bytes=await owner.localExport();check();
 if(bytes.byteLength>64*1024*1024)throw Error("Export exceeds bound");
 const doc=await parseIfc4x3Step(new TextDecoder("utf-8",{fatal:true}).decode(bytes));check();
 if(doc.entities.length>100000)throw Error("Entity count exceeds bound");
 let wall:null|{expressId:string;globalId:string;name:string}=null;
 if(request.phase==="genesis"){if(doc.entities.length!==0)throw Error("Genesis export is not blank")}
 else {
  if(typeof request.name!=="string"||!request.name)throw Error("Expected Name required");
  const matches=doc.entities.filter((e:any)=>e.name==="IFCWALL"&&e.args[2]?.kind==="string"&&e.args[2].value===request.name);
  if(matches.length!==1)throw Error("Expected exactly one matching IFCWALL");
  const e=matches[0],guid=e.args[0];
  if(typeof e.id!=="bigint"||e.id<=0n||e.id>18446744073709551615n||guid?.kind!=="string"||!/^[0-3][0-9A-Za-z_$]{21}$/u.test(guid.value))throw Error("Invalid wall identity");
  if(doc.entities.filter((x:any)=>x.args[0]?.kind==="string"&&x.args[0].value===guid.value).length!==1)throw Error("Duplicate GlobalId");
  wall={expressId:e.id.toString(),globalId:guid.value,name:request.name};
 }
 const after=await owner.head();check();if(after!==before)throw Error("Hub head changed during observation");
 if(!same(await owner.scope()))throw Error("Mounted scope changed");check();
 return {status:"local-observation",binding:{...binding},head:before,wall,authoritativeArtifactReadback:false} as const;
}
