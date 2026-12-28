/** 🏷️ Edition-owned worker Name edits with revision-fenced sparse reversible events. */
import type {Ifc2x3Snapshot,Part21Value} from "../../🧬️schema/📸️snapshot/🟦️.ts";
import {ifc2x3AttributeDeclarations} from "../../🧬️schema/📚️catalog/🟦️.ts";
import {ifc2x3DeclaredValueMutation} from "./🟦️.ts";
type NameValue=Extract<Part21Value,{kind:"str"|"unset"}>;
export interface Ifc2x3NameChange {id:bigint;value:string|null}
interface NameEvent {kind:"entity";id:bigint;before:NameValue;after:NameValue}
export interface Ifc2x3FileNameChange {kind:"header";field:"fileName";value:string}
interface HeaderEvent {kind:"header";before:string;after:string}
type HistoryEvent=NameEvent|HeaderEvent;
/** 🧵️ Own one private snapshot and its monotonic revision namespace inside a worker. */
export class Ifc2x3NameOwner {
 #snapshot:Ifc2x3Snapshot;readonly #owner=crypto.randomUUID();#revision=0n;#undo:HistoryEvent[]=[];#redo:HistoryEvent[]=[];
 constructor(snapshot:Ifc2x3Snapshot){this.#snapshot=structuredClone(snapshot);}
 get revision():string{return `${this.#owner}:${this.#revision}`;}
 get canUndo():boolean{return this.#undo.length>0;}
 get canRedo():boolean{return this.#redo.length>0;}
 snapshot():Ifc2x3Snapshot{return structuredClone(this.#snapshot);}
 #check(revision:string):void{if(revision!==this.revision)throw Error("ifc2x3.name.stale-revision");}
 #location(id:bigint){let index=-1;for(let i=0;i<this.#snapshot.document.instances.length;i++)if(this.#snapshot.document.instances[i]!.id===id){if(index!==-1)throw Error("ifc2x3.name.identity");index=i;}if(index<0)throw Error("ifc2x3.name.identity");const item=this.#snapshot.document.instances[index]!;if(item.entities.length!==1)throw Error("ifc2x3.name.identity");const entity=item.entities[0]!,attributes=ifc2x3AttributeDeclarations(entity.typeName),names=attributes?.map((attribute,i)=>({attribute,i})).filter(row=>row.attribute.name==="Name")??[];if(names.length!==1||names[0]!.attribute.derived)throw Error("ifc2x3.name.declaration");const slot=names[0]!.i,value=entity.arguments[slot];if(!value||(value.kind!=="str"&&value.kind!=="unset")||value.kind==="unset"&&!names[0]!.attribute.optional)throw Error("ifc2x3.name.value");return{index,slot,value,optional:names[0]!.attribute.optional};}
 #apply(id:bigint,expected:NameValue,next:NameValue):void{const where=this.#location(id);if(where.value.kind!==expected.kind||(where.value.kind==="str"&&expected.kind==="str"&&where.value.value!==expected.value))throw Error("ifc2x3.name.target-changed");if(next.kind==="unset"&&!where.optional)throw Error("ifc2x3.name.required");const mutation=ifc2x3DeclaredValueMutation(this.#snapshot,{kind:"set",path:["document","instances",where.index,"entities",0,"arguments",where.slot],value:next});const instances=this.#snapshot.document.instances.slice();instances[where.index]=mutation.instance;this.#snapshot={...this.#snapshot,document:{...this.#snapshot.document,instances}};this.#revision++;}
 setName(revision:string,id:bigint,value:string|null):Ifc2x3NameChange{this.#check(revision);if(typeof id!=="bigint"||id<1n||typeof value!=="string"&&value!==null)throw Error("ifc2x3.name.input");const where=this.#location(id),before=structuredClone(where.value) as NameValue,after:NameValue=value===null?{kind:"unset"}:{kind:"str",value};this.#apply(id,before,after);this.#undo.push({kind:"entity",id,before,after});this.#redo=[];return{id,value};}
 #header():string{const value=this.#snapshot.document.header.fileName[0];if(value?.kind!=="str")throw Error("ifc2x3.header.file-name");return value.value;}
 #applyHeader(expected:string,value:string):void{if(this.#header()!==expected)throw Error("ifc2x3.header.target-changed");const header=this.#snapshot.document.header,fileName=header.fileName.slice();fileName[0]={kind:"str",value};this.#snapshot={...this.#snapshot,document:{...this.#snapshot.document,header:{...header,fileName}}};this.#revision++;}
 setFileName(revision:string,value:string):Ifc2x3FileNameChange{this.#check(revision);if(typeof value!=="string")throw Error("ifc2x3.header.input");for(const char of value){const c=char.codePointAt(0)!;if(c>=0xd800&&c<=0xdfff)throw Error("ifc.header.invalid-scalar");}const before=this.#header();this.#applyHeader(before,value);this.#undo.push({kind:"header",before,after:value});this.#redo=[];return{kind:"header",field:"fileName",value};}
 undo(revision:string):Ifc2x3NameChange|Ifc2x3FileNameChange{this.#check(revision);const event=this.#undo.at(-1);if(!event)throw Error("ifc2x3.name.no-undo");if(event.kind==="header"){this.#applyHeader(event.after,event.before);this.#undo.pop();this.#redo.push(event);return{kind:"header",field:"fileName",value:event.before};}this.#apply(event.id,event.after,event.before);this.#undo.pop();this.#redo.push(event);return{id:event.id,value:event.before.kind==="str"?event.before.value:null};}
 redo(revision:string):Ifc2x3NameChange|Ifc2x3FileNameChange{this.#check(revision);const event=this.#redo.at(-1);if(!event)throw Error("ifc2x3.name.no-redo");if(event.kind==="header"){this.#applyHeader(event.before,event.after);this.#redo.pop();this.#undo.push(event);return{kind:"header",field:"fileName",value:event.after};}this.#apply(event.id,event.before,event.after);this.#redo.pop();this.#undo.push(event);return{id:event.id,value:event.after.kind==="str"?event.after.value:null};}
}
