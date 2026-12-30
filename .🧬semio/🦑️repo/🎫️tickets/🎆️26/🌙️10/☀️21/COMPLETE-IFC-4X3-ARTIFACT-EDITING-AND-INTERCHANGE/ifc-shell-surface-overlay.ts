import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io");
export const geometryFile=resolve(root,"geometry.ts"),surfaceFile=resolve(root,"geometry/surface.ts");
export const preimages=new Map([[geometryFile,"d9bdc6cb15e04c88780aa573911b5112515823fc26b5ca650c6ee9ca460fdc0e"],[surfaceFile,"97d2dee4e8c92c9068a672e3839d95b7b489887847139044ff7f0d09177727f7"]]);
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("shell surface anchor "+a.slice(0,100));return s.replace(a,b)}
export function surfaceSource(s:string){
s=replace(s,` yield;exact(model,['IFCFACEBASEDSURFACEMODEL']);if(!(scale>0)||!Number.isFinite(scale)||!ifcMatrixOrientation(world))reject('Finite positive SI scale and nonsingular world frame required');const field=(entity:IfcEntity,owner:string,name:string)=>ifcGeometryFieldSteps(graph,entity,owner,name),members=ifcAggregate(yield* field(model,'IFCFACEBASEDSURFACEMODEL','FbsmFaces'));if(!members.length)reject('A surface model requires connected face sets');`,` yield;exact(model,['IFCFACEBASEDSURFACEMODEL']);return yield* surfaceGroupsSteps(graph,model,world,scale,maxValues,false);
}
/** 🐚️ Shell-based surfaces retain their declared open/closed shell topology. */
export function* ifcShellBasedSurfaceSteps(graph:IfcGeometryGraph,model:IfcEntity,world:IfcMatrix,scale:number,maxValues:number):IfcIoSteps<Pick<IfcTriangleMesh,'positions'|'indices'>>{
 yield;exact(model,['IFCSHELLBASEDSURFACEMODEL']);return yield* surfaceGroupsSteps(graph,model,world,scale,maxValues,true);
}
function* surfaceGroupsSteps(graph:IfcGeometryGraph,model:IfcEntity,world:IfcMatrix,scale:number,maxValues:number,shellOnly:boolean):IfcIoSteps<Pick<IfcTriangleMesh,'positions'|'indices'>>{
 if(!(scale>0)||!Number.isFinite(scale)||!ifcMatrixOrientation(world))reject('Finite positive SI scale and nonsingular world frame required');const field=(entity:IfcEntity,owner:string,name:string)=>ifcGeometryFieldSteps(graph,entity,owner,name),members=ifcAggregate(yield* field(model,shellOnly?'IFCSHELLBASEDSURFACEMODEL':'IFCFACEBASEDSURFACEMODEL',shellOnly?'SbsmBoundary':'FbsmFaces'));if(!members.length)reject('A surface model requires connected face sets');if(shellOnly&&members.length!==1)reject('A shell-based preview requires one shell');`);
s=replace(s,"const group=graph.ref(value);exact(group,['IFCCONNECTEDFACESET','IFCOPENSHELL','IFCCLOSEDSHELL']);","const group=graph.ref(value);exact(group,shellOnly?['IFCOPENSHELL','IFCCLOSEDSHELL']:['IFCCONNECTEDFACESET','IFCOPENSHELL','IFCCLOSEDSHELL']);");
return s;
}
export function geometrySource(s:string){
s=replace(s,'import {ifcFaceBasedSurfaceSteps} from "./geometry/surface.ts";','import {ifcFaceBasedSurfaceSteps,ifcShellBasedSurfaceSteps} from "./geometry/surface.ts";');
s=replace(s,"'IFCFACEBASEDSURFACEMODEL','IFCEXTRUDEDAREASOLID'","'IFCFACEBASEDSURFACEMODEL','IFCSHELLBASEDSURFACEMODEL','IFCEXTRUDEDAREASOLID'");
s=replace(s,"          if(item.name==='IFCFACEBASEDSURFACEMODEL'){const mesh=await runIfcIoSteps(ifcFaceBasedSurfaceSteps(graph,item,frame,scale,remainingValues),control,'surfaces');await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'represented');continue;}","          if(item.name==='IFCFACEBASEDSURFACEMODEL'||item.name==='IFCSHELLBASEDSURFACEMODEL'){const steps=item.name==='IFCFACEBASEDSURFACEMODEL'?ifcFaceBasedSurfaceSteps(graph,item,frame,scale,remainingValues):ifcShellBasedSurfaceSteps(graph,item,frame,scale,remainingValues);const mesh=await runIfcIoSteps(steps,control,'surfaces');await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'represented');continue;}");
return s;
}
export function updates(){const map=new Map<string,string>();for(const [file,hash] of preimages){const input=readFileSync(file,"utf8");if(createHash("sha256").update(input).digest("hex")!==hash)throw Error("shell surface preimage changed: "+file);map.set(file,file===geometryFile?geometrySource(input):surfaceSource(input))}return map}
export function register(){const map=updates();plugin({name:"shell-surface",setup(build){for(const [file,contents] of map){const filter=new RegExp("^"+file.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(file)}))}}})}
