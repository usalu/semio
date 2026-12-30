import {resolve} from "node:path";
const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),subset=resolve(base,"🏅️standards/4️⃣4/🪆️subsets/✳️any"),earlier=resolve(base,"🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {decodeIfc4}=await import(resolve(subset,"🚪️io/🟦️.ts")),{Ifc4GeometryGraph}=await import(resolve(subset,"🧬️schema/📐️geometry/📖️reader/🟦️.ts")),{proveIfc4ProjectMeasureUnit}=await import(resolve(subset,"🚪️io/project-measure-unit.ts")),{projectSelected}=await import(resolve(base,"📐️geometry/🟦️.ts")),{IfcStepReader}=await import(resolve(earlier,"🚪️io/step-reader.ts")),{prepareIfcStepSource}=await import(resolve(earlier,"🚪️io/step-source.ts")),{captureIfcIoControlScope,ifcCheckpoint}=await import(resolve(earlier,"🚪️io/control.ts"));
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
 const graph=new Ifc4GeometryGraph(snapshot as any),v=graph.values,ratios=list(direction.args[0]);if(!ratios||ratios.length!==3||v.real(ratios[0])!==0||v.real(ratios[1])!==0||v.real(ratios[2])!==1||!(v.real(profile.args[3])!>0)||!(v.real(profile.args[4])!>0)||!(v.real(solid.args[3])!>0))fail();
 for(const [id,owner] of [[shape.id,column.id],[representation.id,shape.id],[solid.id,representation.id],[profile.id,solid.id]]){const uses=incoming.get(id);if(!uses||uses.length!==1||uses[0]!==owner)fail()}
 for(const e of source)if(e.name==="IFCRELVOIDSELEMENT"&&ref(e.args[4])===productId)fail();
 const unit=await proveIfc4ProjectMeasureUnit(graph,"length",revision,current,control.signal,control.yieldControl,control.progress);if(unit.scale10!==0)fail();check();
 const scene=projectSelected(productId,graph,{work:100000,vertices:256,triangles:512,depth:64},({work,budget}:any)=>{check();control.progress("depth-geometry",work,budget);return "continue"});if(scene.status!=="complete"||scene.issues.length||scene.meshes.length!==1||scene.meshes[0].product!==productId||scene.meshes[0].representation!==representation.id)fail();const mesh=scene.meshes[0];if(mesh.vertices.some((p:number[])=>p.some(n=>!Number.isFinite(n)))||mesh.triangles.length!==12)fail();for(const t of mesh.triangles){const [a,b,c]=t.map((i:number)=>mesh.vertices[i]);if(!a||!b||!c)fail();const x=b.map((n:number,i:number)=>n-a[i]),y=c.map((n:number,i:number)=>n-a[i]),area=Math.hypot(x[1]*y[2]-x[2]*y[1],x[2]*y[0]-x[0]*y[2],x[0]*y[1]-x[1]*y[0]);if(!(area>0)||!Number.isFinite(area))fail()}check();
 return {product:column.id,shape:shape.id,representation:representation.id,solid:solid.id,profile:profile.id,unit:unit.unit,scene};
}

async function depthSpan(source:string,solid:bigint,control:Control){
 const scope=captureIfcIoControlScope({signal:control.signal,progress:(e:any)=>control.progress(e.phase,e.completed,e.total)}),opts={...scope.control,maxDepth:64,maxNumericCodeUnits:4096,maxValues:4000000};
 return scope.run(async()=>{const r=new IfcStepReader(await prepareIfcStepSource(source,opts),opts);if(r.text.charCodeAt(0)===0xfeff)r.at=1;await r.take("ISO-10303-21");await r.take(";");await r.take("HEADER");await r.take(";");for(const name of ["FILE_DESCRIPTION","FILE_NAME","FILE_SCHEMA"]){if(await r.word()!==name)fail();await r.value(0);await r.take(";")}await r.take("ENDSEC");await r.take(";");await r.take("DATA");await r.take(";");let result:{start:number;end:number;raw:string}|undefined,count=0;
 while(!await r.is("ENDSEC")){if(++count%256===0)await ifcCheckpoint(opts,"depth-source",r.origin(),source.length);const id=await r.id();await r.take("=");if(await r.is("(")){if(id===solid)fail();await r.take("(");while(!await r.is(")")){await r.word();await r.args()}await r.take(")");await r.take(";");continue}const type=await r.word();if(id!==solid){await r.value(0);await r.take(";");continue}if(result||type!=="IFCEXTRUDEDAREASOLID")fail();await r.take("(");for(let i=0;i<4;i++){if(i)await r.take(",");await r.skip();const from=r.at,start=r.origin(),value=await r.value(0),to=r.at,end=r.source.offset(to-1)+1;if(i===3){const raw=r.text.slice(from,to);if(value.kind!=="real"||raw.length>4096||source.slice(start,end)!==raw)fail();result={start,end,raw}}}await r.take(")");await r.take(";")}
 await r.take("ENDSEC");await r.take(";");await r.take("END-ISO-10303-21");await r.take(";");await r.skip();if(r.at!==r.text.length||!result)fail();return result!});
}

/** 🧵 Ticket-local revision owner for one direct source depth event. */
export class Ifc4DepthOwner{
 #source:string;#id=crypto.randomUUID();#revision=0;#undo:{before:string;after:string}[]=[];#redo:{before:string;after:string}[]=[];
 constructor(source:string){decodeIfc4(source);this.#source=source}
 get revision(){return `${this.#id}:${this.#revision}`}
 export(){return this.#source}
 async preview(revision:string,product:bigint,control:Control){this.#check(revision);const source=this.#source,model=decodeIfc4(source);await proveColumnDepth(model,product,revision,()=>this.revision,control);this.#check(revision);if(this.#source!==source)throw Error("ifc.depth.stale");const scene=projectSelected(product,new Ifc4GeometryGraph(model),{work:100000,vertices:256,triangles:512,depth:64},({work,budget}:any)=>{this.#check(revision);control.signal.throwIfAborted();control.progress("depth-preview",work,budget);return "continue"});this.#check(revision);return scene}
 #check(revision:string){if(revision!==this.revision)throw Error("ifc.depth.stale")}
 async setDepth(revision:string,product:bigint,value:string,control:Control){
  this.#check(revision);if(!/^(?:\d+\.\d*|\d*\.\d+)(?:[Ee][+-]?\d+)?$/.test(value)||value.length>128||!Number.isFinite(Number(value))||Number(value)<=0)fail();const before=this.#source,model=decodeIfc4(before),proof=await proveColumnDepth(model,product,revision,()=>this.revision,control),span=await depthSpan(before,proof.solid,control);this.#check(revision);control.signal.throwIfAborted();if(this.#source!==before)throw Error("ifc.depth.stale");if(span.raw===value)return;const after=before.slice(0,span.start)+value+before.slice(span.end),candidate=decodeIfc4(after);await proveColumnDepth(candidate,product,revision,()=>this.revision,control);this.#check(revision);if(this.#source!==before)throw Error("ifc.depth.stale");this.#source=after;this.#undo.push({before,after});this.#redo=[];this.#revision++;
 }
 undo(revision:string){this.#check(revision);const event=this.#undo.pop();if(!event||event.after!==this.#source)throw Error("ifc.depth.history");this.#source=event.before;this.#redo.push(event);this.#revision++}
 redo(revision:string){this.#check(revision);const event=this.#redo.pop();if(!event||event.before!==this.#source)throw Error("ifc.depth.history");this.#source=event.after;this.#undo.push(event);this.#revision++}
}
