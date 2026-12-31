/** 📦 Composes source-fenced IFC4 column units without changing ordinary files. */
import assert from 'node:assert/strict';import {createHash} from 'node:crypto';import {existsSync,readFileSync} from 'node:fs';import {dirname,relative,resolve} from 'node:path';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc'),io=resolve(root,'🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io');
export const ownerPath=resolve(io,'name-owner.ts'),columnProofPath=resolve(io,'column-depth-proof.ts'),columnUnitPath=resolve(io,'column-length-unit.ts'),exactUnitPath=resolve(io,'exact-project-length.ts'),depthUnitPath=resolve(root,'🔎️details/✏️edit/depth-length-unit.ts');
const digest=(s:string)=>createHash('sha256').update(s).digest('hex'),rel=(from:string,to:string)=>{const s=relative(dirname(from),to).replaceAll('\\','/');return s.startsWith('.')?s:'./'+s;};
function relocate(source:string,from:string,to:string,aliases:ReadonlyMap<string,string>){return source.replace(/\bfrom '([.][^']+)'/gu,(_all,specifier)=>'from '+JSON.stringify(rel(to,aliases.get(specifier)??resolve(dirname(from),specifier))));}
function change(source:string,before:string,after:string,count=1){assert.equal(source.split(before).length-1,count,before);return source.replaceAll(before,()=>after);}
/** 🪄 Builds a guarded virtual source map over the supplied current owner/proof. */
export function columnImperialUpdates(base:ReadonlyMap<string,string>=new Map()):Map<string,string>{
 const updates=new Map(base),read=(path:string)=>updates.get(path)??readFileSync(path,'utf8'),here=import.meta.dirname;
 const inputs=[['ifc4-exact-length.ts','b09aeafcf395f22c5afd15ea9e09b4ecfc8aea00a96c9a1e5bc2b7e1a7a1311a',exactUnitPath],['ifc-depth-length-unit.ts','e5849c9398c41b2a692f4f58baf377ad9879a73177f70d3eadc98b366ad88cbd',depthUnitPath],['ifc4-column-length-unit.ts','653d109c3138b17a0dbfbae7fb4a1b694412ae8a7e5ba6248660741d3fa8bd32',columnUnitPath]] as const;
 for(const [name,pin,path] of inputs){const original=readFileSync(resolve(here,name),'utf8');assert.equal(digest(original),pin,name);const aliases=new Map([['./ifc4-exact-length.ts',exactUnitPath],['./ifc-depth-length-unit.ts',depthUnitPath]]),output=relocate(original,resolve(here,name),path,aliases),existing=updates.get(path);if(existing!==undefined)assert.equal(existing,output,path);else assert.equal(existsSync(path),false,path);updates.set(path,output);}
 let proof=read(columnProofPath);proof=change(proof,'import {proveIfc4ProjectMeasureUnit} from "./project-measure-unit.ts";','import {proveColumnLengthUnit} from "./column-length-unit.ts";');
 proof=change(proof,'revision:string,current:()=>string,control:Control){','revision:string,current:()=>string,control:Control,sourceText:string){');
 proof=change(proof,'const unit=await proveIfc4ProjectMeasureUnit(graph,"length",revision,current,control.signal,control.yieldControl,control.progress);check();','const unit=await proveColumnLengthUnit(snapshot as any,sourceText,revision,current,control);check();');
 proof=change(proof,'unit:unit.unit,scale10:unit.scale10,scene','unitId:unit.unitId,unit:unit.unit,scene');updates.set(columnProofPath,proof);
 let owner=read(ownerPath);const wrapper=' #proveColumn(snapshot:IfcSnapshot,product:bigint,revision:string,control:PrivateLabelControl){const held=this.#snapshot,source=this.#source;if(source===undefined)throw Error("ifc.depth.source");return proveColumnDepth(snapshot,product,revision,()=>this.#source===source&&this.#snapshot===held?this.revision:"",control,source)}\n';
 owner=change(owner,' async setColumnDepth(',wrapper+' async setColumnDepth(');
 for(const [before,after,count] of [
  ['proveColumnDepth(captured,request.product,revision,()=>this.revision,control)','this.#proveColumn(captured,request.product,revision,control)',2],
  ['proveColumnDepth(captured,event.product,revision,()=>this.revision,control)','this.#proveColumn(captured,event.product,revision,control)',1],
  ['proveColumnDepth(candidate,event.product,revision,()=>this.revision,control)','this.#proveColumn(candidate,event.product,revision,control)',1],
  ['proveColumnDepth(snapshot,product,revision,()=>this.revision,control)','this.#proveColumn(snapshot,product,revision,control)',1],
  ['proveColumnDepth({...captured,entities},request.product,revision,()=>this.revision,control)','this.#proveColumn({...captured,entities},request.product,revision,control)',1],
  ['value,scale10:proof.scale10','value,unit:proof.unit',1],
 ] as const)owner=change(owner,before,after,count);
 updates.set(ownerPath,owner);return updates;
}
export const updates=columnImperialUpdates();
