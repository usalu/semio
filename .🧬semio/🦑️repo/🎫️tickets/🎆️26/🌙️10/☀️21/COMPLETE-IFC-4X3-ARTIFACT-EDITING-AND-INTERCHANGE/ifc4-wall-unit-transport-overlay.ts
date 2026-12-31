/** 📦 Composes neutral tagged wall-unit inspection through worker and session. */
import assert from 'node:assert/strict';import {readFileSync} from 'node:fs';import {resolve} from 'node:path';
const prototype=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype');
export const editionPath=resolve(prototype,'edition.ts'),workerPath=resolve(prototype,'edition-worker.ts');
function once(source:string,before:string,after:string){assert.equal(source.split(before).length,2,before);return source.replace(before,()=>after)}
/** 🔐 Normalizes IFC2X3 SI proof only and requires IFC4 owner-proved tagged units. */
export function wallTransportUpdates(base:ReadonlyMap<string,string>=new Map()):Map<string,string>{
 const updates=new Map(base),read=(path:string)=>updates.get(path)??readFileSync(path,'utf8');let session=read(editionPath),worker=read(workerPath);
 session=once(session,'{kind:"wall-depth-inspection";revision:string;product:bigint;requestId:string;solid:bigint;representation:bigint;value:string;scale10:number}','{kind:"wall-depth-inspection";revision:string;product:bigint;requestId:string;solid:bigint;representation:bigint;value:string;unit:DepthLengthUnit}');
 const start=session.indexOf('  inspectWallDepthAtRevision('),end=session.indexOf('  edit(edit: EditionEdit',start);assert.ok(start>0&&end>start);const original=session.slice(start,end),edited=once(original,'||!Number.isInteger(response.scale10)||response.scale10< -18||response.scale10>18)throw Error("ifc.depth.stale");return response',')throw Error("ifc.depth.stale");const unit=readDepthLengthUnit(response.unit);if(!unit||this.#edition==="IFC2X3"&&unit.kind!=="si")throw Error("ifc.depth.unit");return {...response,unit}');session=session.slice(0,start)+edited+session.slice(end);
 worker='import {readDepthLengthUnit} from "../../../../../🔎️details/✏️edit/depth-length-unit.ts";\n'+worker;
 worker=once(worker,'let editor: Editor | undefined;','let editor: Editor | undefined;\nlet editorEdition: "IFC4" | "IFC2X3" | undefined;');
 worker=once(worker,'  editor=prepared.opened;\n  worker.postMessage({kind:"opened",preview:prepared.preview,state:state(editor.owner)});','  editor=prepared.opened;editorEdition=request.edition;\n  worker.postMessage({kind:"opened",preview:prepared.preview,state:state(editor.owner)});');
 worker=once(worker,'const result=await o.inspectWallDepth(data.revision,data.product,{signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress});worker.postMessage({kind:"wall-depth-inspection",requestId:data.requestId,...result})','const result=await o.inspectWallDepth(data.revision,data.product,{signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress});const unit=readDepthLengthUnit(editorEdition==="IFC2X3"?{kind:"si",scale10:result.scale10}:editorEdition==="IFC4"?result.unit:undefined);if(!unit)throw Error("ifc.depth.unit");const {scale10:_,unit:__,...inspection}=result;worker.postMessage({kind:"wall-depth-inspection",requestId:data.requestId,...inspection,unit})');
 updates.set(editionPath,session);updates.set(workerPath,worker);return updates;
}
