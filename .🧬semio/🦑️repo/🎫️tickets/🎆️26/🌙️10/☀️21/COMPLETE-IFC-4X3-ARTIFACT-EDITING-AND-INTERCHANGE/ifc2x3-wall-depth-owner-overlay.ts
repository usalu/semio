/** 🔒 Builds an isolated IFC2X3 wall-depth owner overlay for exact tests. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";

const artifact=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc");
const details=resolve(artifact,"🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details");
const scanner=resolve(artifact,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/column-depth-source.ts");
const proof=resolve(import.meta.dirname,"ifc2x3-wall-depth-proof.ts");
export const wallDepthOwnerPath=resolve(details,"name-owner.ts");
const replace=(s:string,a:string,b:string)=>{
  assert.equal(s.split(a).length,2,"IFC2X3 wall depth overlay anchor");
  return s.replace(a,()=>b);
};

export function wallDepthOwnerCandidate(source:string){
  let s='import {proveWallDepth} from '+JSON.stringify(relative(details,proof))+';\nimport {depthSpan} from '+JSON.stringify(relative(details,scanner))+';\n'+source;
  const event='type HistoryEvent=';
  s=replace(s,event,`type WallDepthEvent={kind:"wall-depth";product:bigint;solid:bigint;representation:bigint;sourceOriginal:string;before:string;after:string};
type WallDepthScene=Awaited<ReturnType<typeof proveWallDepth>>["scene"];
type WallDepthPrepared={token:string;revision:string;snapshot:Ifc2x3Snapshot;candidate:Ifc2x3Snapshot;direction:"set"|"undo"|"redo";event:WallDepthEvent;scene:WallDepthScene};
`+event+'WallDepthEvent|');
  const field='#snapshot:Ifc2x3Snapshot;';
  s=replace(s,field,field+'#wallDepth=new Map<bigint,string>();#wallPrepared:WallDepthPrepared|undefined;');
  const method=" snapshot():Ifc2x3Snapshot";
  s=replace(s,method,` /** 📐 Prepare a native wall edit without publishing geometry or history. */
 async prepareWallDepth(revision:string,request:{product:bigint;value:string},control:PrivateLabelControl){
  this.#check(revision);
  const source=this.#source,snapshot=this.#snapshot;
  if(source===undefined)throw Error("ifc.wall-depth.source");
  const proof=await proveWallDepth(snapshot,request.product,revision,()=>this.revision,control);
  const span=await depthSpan(source,proof.solid,control);
  const before=this.#wallDepth.get(proof.solid)??span.raw;
  const event:WallDepthEvent={kind:"wall-depth",product:request.product,solid:proof.solid,representation:proof.body,sourceOriginal:span.raw,before,after:request.value};
  return this.#prepareWallDepth(revision,snapshot,event,"set",proof,control);
 }

 async #prepareWallDepth(revision:string,snapshot:Ifc2x3Snapshot,event:WallDepthEvent,direction:"set"|"undo"|"redo",proof:Awaited<ReturnType<typeof proveWallDepth>>,control:PrivateLabelControl){
  control.signal.throwIfAborted();
  this.#check(revision);
  const undo=direction==="undo",current=undo?event.after:event.before,next=undo?event.before:event.after;
  if(snapshot!==this.#snapshot||proof.solid!==event.solid||proof.body!==event.representation||(this.#wallDepth.get(event.solid)??event.sourceOriginal)!==current)throw Error("ifc.wall-depth.stale");
  if(!/^(?:\\d+\\.\\d*|\\d*\\.\\d+)(?:[Ee][+-]?\\d+)?$/u.test(next)||next.length>128||!Number.isFinite(Number(next))||Number(next)<=0)throw Error("ifc.wall-depth.value");
  if(next===current)return {unchanged:true as const,product:event.product,representation:event.representation,scene:structuredClone(proof.scene)};
  if(!this.#wallDepth.has(event.solid)&&this.#wallDepth.size>=32)throw Error("ifc.wall-depth.capacity");
  const instances=snapshot.document.instances.slice(),index=instances.findIndex(item=>item.id===event.solid);
  const instance=instances[index],entity=instance?.entities[0],args=entity?.arguments.slice();
  if(!instance||instance.entities.length!==1||entity?.typeName!=="IFCEXTRUDEDAREASOLID"||args?.[3]?.kind!=="real")throw Error("ifc.wall-depth.source");
  const parsed=parsePositiveDecimal(next);
  args[3]={kind:"real",value:{negative:false,coefficient:parsed.coefficient,scale:0,exponent:parsed.exponent}};
  instances[index]={...instance,entities:[{...entity,arguments:args}]};
  const candidate={...snapshot,document:{...snapshot.document,instances}};
  const projected=await proveWallDepth(candidate,event.product,revision,()=>this.revision,control);
  this.#check(revision);
  control.signal.throwIfAborted();
  if(snapshot!==this.#snapshot||projected.body!==event.representation||projected.solid!==event.solid)throw Error("ifc.wall-depth.stale");
  const token=crypto.randomUUID();
  this.#wallPrepared={token,revision,snapshot,candidate,direction,event,scene:projected.scene};
  return {token,product:event.product,representation:event.representation,solid:event.solid,sourceOriginal:event.sourceOriginal,scene:structuredClone(projected.scene)};
 }

 /** ↩️ Prepare the shared next wall-depth history event for an atomic view update. */
 async prepareWallDepthHistory(revision:string,direction:"undo"|"redo",control:PrivateLabelControl){
  this.#check(revision);
  const snapshot=this.#snapshot,source=this.#source,event=(direction==="undo"?this.#undo:this.#redo).at(-1);
  if(event?.kind!=="wall-depth")return {nonDepth:true as const};
  if(source===undefined)throw Error("ifc.wall-depth.source");
  const proof=await proveWallDepth(snapshot,event.product,revision,()=>this.revision,control);
  if((await depthSpan(source,event.solid,control)).raw!==event.sourceOriginal)throw Error("ifc.wall-depth.source");
  return this.#prepareWallDepth(revision,snapshot,event,direction,proof,control);
 }

 /** 🧾 Publish a previously proved sparse depth event only after the caller staged the view. */
 async commitWallDepth(revision:string,token:string,control:PrivateLabelControl){
  this.#check(revision);
  const prepared=this.#wallPrepared;
  if(!prepared||prepared.token!==token||prepared.revision!==revision||prepared.snapshot!==this.#snapshot)throw Error("ifc.wall-depth.stale");
  this.#wallPrepared=undefined;
  control.signal.throwIfAborted();
  const {event,direction}=prepared,undo=direction==="undo",value=undo?event.before:event.after;
  if(undo&&this.#undo.at(-1)!==event||direction==="redo"&&this.#redo.at(-1)!==event)throw Error("ifc.wall-depth.stale");
  this.#snapshot=prepared.candidate;
  if(value===event.sourceOriginal)this.#wallDepth.delete(event.solid);
  else this.#wallDepth.set(event.solid,value);
  if(direction==="set"){this.#undo.push(event);this.#redo=[];}
  else if(undo){this.#undo.pop();this.#redo.push(event);}
  else{this.#redo.pop();this.#undo.push(event);}
  this.#revision++;
  return {kind:"wall-depth" as const,id:event.solid,product:event.product,representation:event.representation,value,sourceOriginal:event.sourceOriginal,scene:prepared.scene};
 }
`+method);
  const dispatch='if(event.kind==="property"||event.kind==="property-scalar"||event.kind==="fork-property"||event.kind==="material-name"||event.kind==="material-replacement")';
  assert.equal(s.split(dispatch).length,3);
  return s.replaceAll(dispatch,dispatch.replace('if(','if(event.kind==="wall-depth"||'));
}

export function registerWallDepthCandidate(){
  const source=wallDepthOwnerCandidate(readFileSync(wallDepthOwnerPath,"utf8"));
  Bun.plugin({name:"ifc2x3-wall-depth-owner",setup(builder){
    builder.onLoad({filter:/name-owner[.]ts$/u},({path})=>path===wallDepthOwnerPath?{contents:source,loader:"ts",resolveDir:details}:undefined);
  }});
}
