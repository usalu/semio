/** 🧷 Virtual owner-side retained baseline and revision-CAS label operation. */
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {plugin} from "bun";
import {labelEquivalenceOverlayV1} from "./native-private-label-equivalence";
const ownerPath=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts"),donor=resolve(import.meta.dirname,"native-private-label-equivalence-core.ts");
const anchor="export class Ifc2x3NameOwner {";
const methods=`
 #heldLabels=new Map<string,{proof:Awaited<ReturnType<Ifc2x3NameOwner["snapshotPrivateLabelV1"]>>;abort:AbortController;busy:boolean}>();
 async holdPrivateLabelV1(revision:string,request:{product:bigint;set:bigint;relation:bigint;property:bigint},control:PrivateLabelControl){
  this.#check(revision);control.signal.throwIfAborted();if(this.#heldLabels.size>=8)throw Error("ifc.label.hold-capacity");
  const proof=await this.snapshotPrivateLabelV1(revision,request,control);
  control.signal.throwIfAborted();this.#check(revision);if(this.#heldLabels.size>=8)throw Error("ifc.label.hold-capacity");
  const token=crypto.randomUUID();if(this.#heldLabels.has(token))throw Error("ifc.label.hold-identity");
  this.#heldLabels.set(token,{proof,abort:new AbortController(),busy:false});return token;
 }
 releasePrivateLabelV1(token:string){const held=this.#heldLabels.get(token);if(!held)return;this.#heldLabels.delete(token);held.abort.abort(new Error("ifc.label.hold-retired"))}
 async #withHeldLabel<T>(revision:string,token:string,control:PrivateLabelControl,apply:(proof:Awaited<ReturnType<Ifc2x3NameOwner["snapshotPrivateLabelV1"]>>,owned:PrivateLabelControl)=>Promise<T>):Promise<T>{
  this.#check(revision);control.signal.throwIfAborted();const held=this.#heldLabels.get(token);if(!held||held.busy)throw Error("ifc.label.hold-unavailable");
  held.busy=true;const owned={...control,signal:AbortSignal.any([control.signal,held.abort.signal])};
  try{
   const {product,relation,set,property}=held.proof;
   const proof=await this.snapshotPrivateLabelV1(revision,{product,relation,set,property},owned);
   owned.signal.throwIfAborted();this.#check(revision);
   if(this.#heldLabels.get(token)!==held||!samePrivateLabelV1(held.proof,proof))throw Error("ifc.label.target-changed");
   return await apply(proof,owned);
  }finally{held.busy=false}
 }
 async recheckHeldPrivateLabelV1(revision:string,token:string,control:PrivateLabelControl){
  return this.#withHeldLabel(revision,token,control,async proof=>Object.freeze({revision:proof.revision,product:proof.product,relation:proof.relation,set:proof.set,property:proof.property,raw:proof.raw,type:proof.type,unit:proof.unit,value:proof.value}));
 }
 async applyHeldPrivateLabelV1(revision:string,token:string,value:string,control:PrivateLabelControl){
  return this.#withHeldLabel(revision,token,control,async(proof,owned)=>{
   owned.signal.throwIfAborted();this.#check(revision);
   const change=await this.setPrivateLabel(revision,{product:proof.product,relation:proof.relation,set:proof.set,property:proof.property,value},owned);
   this.releasePrivateLabelV1(token);return change;
  });
 }
`;
/** 🔒 Compose only over the exact existing owner source and equivalence cut. */
export function labelRetentionOverlayV1(base:string):string {
 const source=labelEquivalenceOverlayV1(base);
 if(source.split(anchor).length!==2||source.includes("#heldLabels="))throw Error("ifc.label.retention-overlay");
 return `import {samePrivateLabelV1} from ${JSON.stringify(donor)};\n`+source.replace(anchor,anchor+methods);
}
export function registerLabelRetentionV1(){
 const source=labelRetentionOverlayV1(readFileSync(ownerPath,"utf8"));
 plugin({name:"private-label-retention-v1",setup(build){build.onLoad({filter:new RegExp("^"+ownerPath.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents:source,loader:"ts",resolveDir:dirname(ownerPath)}))}});
}
