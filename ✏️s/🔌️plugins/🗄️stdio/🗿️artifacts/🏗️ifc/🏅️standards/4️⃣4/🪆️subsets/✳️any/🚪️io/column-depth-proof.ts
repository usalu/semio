import {Ifc4GeometryGraph} from "../🧬️schema/📐️geometry/📖️reader/🟦️.ts";
import {proveIfc4ProjectMeasureUnit} from "./project-measure-unit.ts";
import {projectSelected} from "../../../../../📐️geometry/🟦️.ts";
type Control={signal:AbortSignal;yieldControl:()=>Promise<void>;progress:(phase:string,completed:number,total:number)=>void};
type Value={kind:string;value?:any};type Entity={id:bigint;name:string;args:Value[];complex?:unknown[]};type Snapshot={entities:Entity[]};
const ref=(v:Value|undefined)=>v?.kind==="reference"?v.value as bigint:undefined;
const list=(v:Value|undefined)=>v?.kind==="aggregate"&&Array.isArray(v.value)?v.value as Value[]:undefined;
const singleton=(v:Value|undefined)=>{const a=list(v);return a?.length===1?ref(a[0]):undefined};
const fail=():never=>{throw Error("ifc.depth.unsupported")};

/** 🧱 Prove exclusive direct IFC4 rectangle extrusion ownership on the current snapshot. */
export async function proveColumnDepth(snapshot:Snapshot,productId:bigint,revision:string,current:()=>string,control:Control){
 const source=snapshot.entities,length=source.length;if(!revision||length<1||length>4096||typeof productId!=="bigint"||productId<1n)fail();
 const check=()=>{control.signal.throwIfAborted();if(current()!==revision||snapshot.entities!==source||source.length!==length)throw Error("ifc.depth.stale")};let work=0;
 const step=()=>{if(++work>1000000)fail();if(work%256===0){check();control.progress("depth-ownership",work,0);return control.yieldControl().then(check)}};
 const entities=new Map<bigint,Entity>(),incoming=new Map<bigint,bigint[]>();check();
 for(const e of source){if(e.id<1n||entities.has(e.id)||e.complex?.length||e.args.length>65536)fail();entities.set(e.id,e);const stack:Value[]=[...e.args];while(stack.length){const v=stack.pop()!,id=ref(v);if(id!==undefined){const uses=incoming.get(id);if(uses)uses.push(e.id);else incoming.set(id,[e.id])}const nested=v.kind==="aggregate"?v.value:v.kind==="typedValue"?v.value?.items:undefined;if(nested!==undefined){if(!Array.isArray(nested)||nested.length>65536)fail();for(const item of nested)stack.push(item)}const pending=step();if(pending)await pending}const pending=step();if(pending)await pending}
 const get=(id:bigint|undefined,name:string,count:number)=>{const e=id===undefined?undefined:entities.get(id);if(!e||e.name!==name||e.args.length!==count)fail();return e!};
 const column=get(productId,"IFCCOLUMN",9),shape=get(ref(column.args[6]),"IFCPRODUCTDEFINITIONSHAPE",3),representation=get(singleton(shape.args[2]),"IFCSHAPEREPRESENTATION",4),solid=get(singleton(representation.args[3]),"IFCEXTRUDEDAREASOLID",4),profile=get(ref(solid.args[0]),"IFCRECTANGLEPROFILEDEF",5),direction=get(ref(solid.args[2]),"IFCDIRECTION",1);
 if(representation.args[1]?.kind!=="string"||representation.args[1].value!=="Body"||representation.args[2]?.kind!=="string"||representation.args[2].value!=="SweptSolid"||profile.args[0]?.kind!=="enum"||profile.args[0].value!=="AREA"||solid.args[3]?.kind!=="real")fail();
 const graph=new Ifc4GeometryGraph(snapshot as any),v=graph.values as unknown as {real:(value:Value|undefined)=>number|undefined},ratios=list(direction.args[0]);if(!ratios||ratios.length!==3||v.real(ratios[0])!==0||v.real(ratios[1])!==0||v.real(ratios[2])!==1||!(v.real(profile.args[3])!>0)||!(v.real(profile.args[4])!>0)||!(v.real(solid.args[3])!>0))fail();
 for(const [id,owner] of [[shape.id,column.id],[representation.id,shape.id],[solid.id,representation.id],[profile.id,solid.id]]){const uses=incoming.get(id);if(!uses||uses.length!==1||uses[0]!==owner)fail()}
 for(const e of source)if(e.name==="IFCRELVOIDSELEMENT"&&ref(e.args[4])===productId)fail();
 const unit=await proveIfc4ProjectMeasureUnit(graph,"length",revision,current,control.signal,control.yieldControl,control.progress);check();
 const scene=projectSelected(productId,graph,{work:100000,vertices:256,triangles:512,depth:64},({work,budget}:any)=>{check();control.progress("depth-geometry",work,budget);return "continue"});if(scene.status!=="complete"||scene.issues.length||scene.meshes.length!==1||scene.meshes[0].product!==productId||scene.meshes[0].representation!==representation.id)fail();const mesh=scene.meshes[0];if(mesh.vertices.some((p:number[])=>p.some(n=>!Number.isFinite(n)))||mesh.triangles.length!==12)fail();for(const t of mesh.triangles){const [a,b,c]=t.map((i:number)=>mesh.vertices[i]);if(!a||!b||!c)fail();const x=b.map((n:number,i:number)=>n-a[i]),y=c.map((n:number,i:number)=>n-a[i]),area=Math.hypot(x[1]*y[2]-x[2]*y[1],x[2]*y[0]-x[0]*y[2],x[0]*y[1]-x[1]*y[0]);if(!(area>0)||!Number.isFinite(area))fail()}check();
 return {product:column.id,shape:shape.id,representation:representation.id,solid:solid.id,profile:profile.id,unit:unit.unit,scene};
}

