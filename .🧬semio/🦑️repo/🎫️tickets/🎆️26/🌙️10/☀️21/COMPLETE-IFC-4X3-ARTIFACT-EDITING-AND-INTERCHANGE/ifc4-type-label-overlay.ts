/** 🪟 Compose a distinct selected-type label authority into IFC4. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { plugin } from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),io=resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io"),owner=resolve(io,"name-owner.ts"),proof=resolve(io,"type-label-proof.ts");
const one=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error(`type label anchor: ${a}`);return s.replace(a,()=>b)};
export function typeLabelUpdates(){
 const updates=new Map<string,string>([[proof,readFileSync(new URL("./ifc4-type-label-proof.ts",import.meta.url),"utf8")]]);let s=readFileSync(owner,"utf8");
 s=one(s,'import {decodeIfc4} from "./🟦️.ts";','import {decodeIfc4} from "./🟦️.ts";\nimport {proveTypeLabel,type TypeLabelAddress} from "./type-label-proof.ts";');
 s=one(s,'type HistoryEvent=NameEvent|HeaderEvent|PrivateLabelEvent|PrivateScalarEvent;',`type TypeLabelEvent={kind:"type-property";type:bigint;set:bigint;property:bigint;index:number;slot:number;before:string;after:string;occurrences:number};
type TypeLabelChange={kind:"type-property";id:bigint;type:bigint;set:bigint;property:bigint;slot:number;value:string;unchanged?:true};
type HistoryEvent=NameEvent|HeaderEvent|PrivateLabelEvent|PrivateScalarEvent|TypeLabelEvent;`);
 const start=s.indexOf(' async #applyPrivateLabel('),end=s.indexOf(' async setPrivateLabel(',start);if(start<0||end<0)throw Error("type label apply anchor");
 let apply=s.slice(start,end).replaceAll('#applyPrivateLabel','#applyTypeLabel').replaceAll('PrivateLabelEvent','TypeLabelEvent').replaceAll('PrivateLabelChange','TypeLabelChange').replace('return{kind:"property",id:event.property,product:event.product,set:event.set,relation:event.relation,property:event.property,slot:event.slot,value:next};','return{kind:"type-property",id:event.property,type:event.type,set:event.set,property:event.property,slot:event.slot,value:next};');
 apply=one(apply,'const captured=this.#snapshot,entity=this.#snapshot.entities[event.index];','const captured=this.#snapshot,proof=await proveTypeLabel(captured,{type:event.type,set:event.set,property:event.property},revision,()=>this.revision,control),entity=this.#snapshot.entities[event.index];if(proof.index!==event.index||proof.slot!==event.slot||proof.occurrences!==event.occurrences)throw Error("ifc.type-label.stale");');
 s=s.slice(0,end)+apply+s.slice(end);
 const methods=` async checkPrivateTypeLabel(revision:string,request:TypeLabelAddress,requestId:string,control:PrivateLabelControl){this.#check(revision);if(this.#source===undefined)throw Error("ifc.type-label.source");const captured=this.#snapshot,proof=await proveTypeLabel(captured,request,revision,()=>this.revision,control);this.#check(revision);if(captured!==this.#snapshot)throw Error("ifc.type-label.stale");return {kind:"type-property-eligibility" as const,revision,requestId,...request,value:proof.value,occurrences:proof.occurrences,eligible:true as const};}
 async setPrivateTypeLabel(revision:string,request:TypeLabelAddress&{value:string},control:PrivateLabelControl):Promise<TypeLabelChange>{this.#check(revision);if(this.#source===undefined)throw Error("ifc.type-label.source");const value=validateLabelPayload({value:request.value},"IFC4"),captured=this.#snapshot,proof=await proveTypeLabel(captured,request,revision,()=>this.revision,control);this.#check(revision);if(captured!==this.#snapshot)throw Error("ifc.type-label.stale");if(value===proof.value)return {kind:"type-property",id:request.property,...request,slot:proof.slot,value,unchanged:true};return await this.#applyTypeLabel({kind:"type-property",type:request.type,set:request.set,property:request.property,index:proof.index,slot:proof.slot,before:proof.value,after:value,occurrences:proof.occurrences},"set",revision,control);}
`;
 s=one(s,' async undoControlled(',methods+' async undoControlled(');
 s=one(s,'return event?.kind==="property-scalar"?await this.#applyPrivateScalar(event,"undo",revision,control):','return event?.kind==="type-property"?await this.#applyTypeLabel(event,"undo",revision,control):event?.kind==="property-scalar"?await this.#applyPrivateScalar(event,"undo",revision,control):');
 s=one(s,'return event?.kind==="property-scalar"?await this.#applyPrivateScalar(event,"redo",revision,control):','return event?.kind==="type-property"?await this.#applyTypeLabel(event,"redo",revision,control):event?.kind==="property-scalar"?await this.#applyPrivateScalar(event,"redo",revision,control):');
 s=s.replaceAll('Promise<Ifc4NameChange|Ifc4FileNameChange|PrivateLabelChange|PrivateScalarChange>', 'Promise<Ifc4NameChange|Ifc4FileNameChange|PrivateLabelChange|PrivateScalarChange|TypeLabelChange>');
 s=s.replaceAll('event.kind==="property"||event.kind==="property-scalar")throw', 'event.kind==="property"||event.kind==="property-scalar"||event.kind==="type-property")throw');
 updates.set(owner,s);return updates;
}
export function register(){const updates=typeLabelUpdates();plugin({name:"ifc4-type-label",setup(builder){builder.onResolve({filter:/type-label-proof[.]ts$/u},()=>({path:proof}));for(const[path,contents]of updates)builder.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}));}})}
