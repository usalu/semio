import {decodeIfc4} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts";
import {Ifc4GeometryGraph} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/📖️reader/🟦️.ts";
import {proveIfc4ProjectMeasureUnit} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/project-measure-unit.ts";
import {projectSelected} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/🟦️.ts";
import {IfcStepReader} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-reader.ts";
import {prepareIfcStepSource} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-source.ts";
type Control={signal:AbortSignal;yieldControl:()=>Promise<void>;progress:(phase:string,completed:number,total:number)=>void};
type Field={id:bigint;before:string;after:string;start:number;end:number};
type Span={raw:string;start:number;end:number};
type Scanned={name:string;values:Map<string,Span>};
function fail():never{throw Error("ifc.rail-depth.unsupported")}
function decimal(value:string,allowZero=false){
 if(value.length>128)fail();const match=/^([+-]?)(?:(\d+)(?:\.(\d*))?|\.(\d+))(?:[Ee]([+-]?\d+))?$/.exec(value);if(!match)fail();
 const exponent=Number(match[5]??"0");if(!Number.isSafeInteger(exponent)||Math.abs(exponent)>30)fail();
 const fraction=match[3]??match[4]??"";let integer=BigInt((match[2]??"0")+fraction),scale=fraction.length-exponent;
 if(match[1]==="-"&&integer!==0n)fail();if(scale<0){integer*=10n**BigInt(-scale);scale=0}while(scale>0&&integer%10n===0n){integer/=10n;scale--}
 if(scale>12||Math.max(1,integer.toString().length-scale)>15||!Number.isFinite(Number(value))||integer===0n&&!allowZero||integer!==0n&&integer*1000000000n<10n**BigInt(scale))fail();
 return {integer,scale};
}
function zero(value:string){return decimal(value,true).integer===0n}
function multiply(a:string,b:string){
 const x=decimal(a),y=decimal(b);let integer=x.integer*y.integer,scale=x.scale+y.scale;
 if(scale===0)return integer.toString()+".0";
 while(scale>1&&integer%10n===0n){integer/=10n;scale--}
 const text=integer.toString().padStart(scale+1,"0");return text.slice(0,-scale)+"."+text.slice(-scale);
}
function equal(a:string,b:string){const x=decimal(a),y=decimal(b);return x.integer*10n**BigInt(y.scale)===y.integer*10n**BigInt(x.scale)}
function values(depth:string,length:string,width:string,scale:number){const area=scale===-3?multiply(multiply(depth,length),"0.000001"):multiply(depth,length),volume=scale===-3?multiply(multiply(area,width),"0.001"):multiply(area,width),result=[depth,depth,area,area,volume,volume];result.forEach(value=>decimal(value));return result}
function splice(source:string,fields:Field[],which:"before"|"after"){
 let result=source;for(const f of [...fields].sort((a,b)=>b.start-a.start))result=result.slice(0,f.start)+f[which]+result.slice(f.end);return result;
}
async function scanSource(source:string,control:Control){
 const opts={signal:control.signal,progress:(event:{phase:string;completed:number;total:number})=>control.progress(event.phase,event.completed,event.total),maxDepth:64,maxNumericCodeUnits:4096,maxValues:1000000},r=new IfcStepReader(await prepareIfcStepSource(source,opts),opts),records=new Map<bigint,Scanned>();
 if(r.text.charCodeAt(0)===0xfeff)r.at=1;await r.take("ISO-10303-21");await r.take(";");await r.take("HEADER");await r.take(";");for(const name of ["FILE_DESCRIPTION","FILE_NAME","FILE_SCHEMA"]){if(await r.word()!==name)fail();await r.value(0);await r.take(";")}await r.take("ENDSEC");await r.take(";");await r.take("DATA");await r.take(";");let count=0;
 while(!await r.is("ENDSEC")){
  if(++count>4096)fail();if(count%128===0){control.signal.throwIfAborted();control.progress("rail-depth-source",r.origin(),source.length);await control.yieldControl();control.signal.throwIfAborted()}
  const id=await r.id();await r.take("=");if(await r.is("(")||records.has(id))fail();const name=await r.word(),values=new Map<string,Span>();
  const value=async(path:number[],depth:number):Promise<void>=>{if(depth>64)fail();if(await r.is("(")){await r.take("(");let index=0;if(!await r.is(")")){for(;;){await value([...path,index++],depth+1);if(!await r.is(","))break;await r.take(",")}}await r.take(")");return}await r.skip();const from=r.at,start=r.origin(),parsed=await r.value(depth),end=r.source.offset(r.at-1)+1;if(parsed.kind==="real"){const raw=r.text.slice(from,r.at);if(source.slice(start,end)!==raw)fail();values.set(path.join("."),{raw,start,end})}};
  await r.take("(");let index=0;if(!await r.is(")")){for(;;){await value([index++],0);if(!await r.is(","))break;await r.take(",")}}await r.take(")");await r.take(";");records.set(id,{name,values});
 }
 await r.take("ENDSEC");await r.take(";");await r.take("END-ISO-10303-21");await r.take(";");await r.skip();if(r.at!==r.text.length)fail();control.signal.throwIfAborted();return records;
}
async function prove(source:string,product:bigint,control:Control,records:Map<bigint,Scanned>){
 const model=decodeIfc4(source),rows=model.entities;if(rows.length<1||rows.length>4096)fail();
 const graph=new Ifc4GeometryGraph(model),v=graph.values,entities=new Map<bigint,any>(),incoming=new Map<bigint,bigint[]>(),protectedIds=new Set<bigint>();let work=0;
 const step=async()=>{if(++work>1000000)fail();if(work%256===0){control.signal.throwIfAborted();control.progress("rail-depth-ownership",work,0);await control.yieldControl();control.signal.throwIfAborted()}};
 for(const e of rows){if(e.id<1n||entities.has(e.id)||e.complex?.length||e.args.length>65536)fail();entities.set(e.id,e);const stack=[...e.args];while(stack.length){const value:any=stack.pop(),id=v.reference(value);if(id!==undefined){const uses=incoming.get(id)??[];uses.push(e.id);incoming.set(id,uses)}const children=v.aggregate(value)??v.typed(value)?.items;if(children){if(children.length>65536)fail();stack.push(...children)}await step()}await step()}
 const get=(id:bigint|undefined,name:string,count:number)=>{const e=id===undefined?undefined:entities.get(id);if(!e||e.name!==name||records.get(e.id)?.name!==name||e.args.length!==count)fail();protectedIds.add(e.id);return e};
 const raw=(id:bigint,...path:number[])=>{const span=records.get(id)?.values.get(path.join("."));if(!span)fail();return span.raw};
 const only=(id:bigint,owner:bigint)=>{const uses=incoming.get(id);if(!uses||uses.length!==1||uses[0]!==owner)fail()};
 const wall=get(product,"IFCWALLSTANDARDCASE",9),shape=get(v.reference(wall.args[6]),"IFCPRODUCTDEFINITIONSHAPE",3),reps=v.aggregate(shape.args[2]);if(!reps||reps.length!==2)fail();
 const representations=reps.map((x:any)=>get(v.reference(x),"IFCSHAPEREPRESENTATION",4)),axis=representations.find((e:any)=>v.text(e.args[1])==="Axis"&&v.text(e.args[2])==="Curve2D"),body=representations.find((e:any)=>v.text(e.args[1])==="Body"&&v.text(e.args[2])==="SweptSolid");if(!axis||!body||axis.id===body.id)fail();
 const ac=get(v.reference(axis.args[0]),"IFCGEOMETRICREPRESENTATIONSUBCONTEXT",10),bc=get(v.reference(body.args[0]),"IFCGEOMETRICREPRESENTATIONSUBCONTEXT",10);if(v.text(ac.args[0])!=="Axis"||v.text(bc.args[0])!=="Body"||v.text(ac.args[1])!=="Model"||v.text(bc.args[1])!=="Model"||v.enumeration(ac.args[8])!=="GRAPH_VIEW"||v.enumeration(bc.args[8])!=="MODEL_VIEW"||v.reference(ac.args[6])!==v.reference(bc.args[6]))fail();get(v.reference(bc.args[6]),"IFCGEOMETRICREPRESENTATIONCONTEXT",6);
 const one=(value:any)=>{const list=v.aggregate(value);if(!list||list.length!==1)fail();return v.reference(list[0])};
 const solid=get(one(body.args[3]),"IFCEXTRUDEDAREASOLID",4),profile=get(v.reference(solid.args[0]),"IFCRECTANGLEPROFILEDEF",5),dir=get(v.reference(solid.args[2]),"IFCDIRECTION",1),line=get(one(axis.args[3]),"IFCPOLYLINE",1);
 const length=raw(profile.id,3),width=raw(profile.id,4);decimal(length);decimal(width);const l=Number(length),w=Number(width);
 const coordinates=(entity:any)=>{const a=v.aggregate(entity.args[0]);if(!a)fail();return a.map((x:any)=>v.real(x))};
 const ratios=coordinates(dir),points=v.aggregate(line.args[0]);if(!points||points.length!==2)fail();const pointEntities=points.map((x:any)=>get(v.reference(x),"IFCCARTESIANPOINT",1)),xy=pointEntities.map(coordinates),pointRaw=(point:any)=>[raw(point.id,0,0),raw(point.id,0,1)];const rawStart=pointRaw(pointEntities[0]),rawEnd=pointRaw(pointEntities[1]);if(!zero(rawStart[0])||!zero(rawStart[1])||!zero(rawEnd[1])||!equal(rawEnd[0],length))fail();
 if(!zero(raw(dir.id,0,0))||!zero(raw(dir.id,0,1))||!equal(raw(dir.id,0,2),"1."))fail();
 if(JSON.stringify(ratios)!=="[0,0,1]"||JSON.stringify(xy)!==JSON.stringify([[0,0],[l,0]])||v.enumeration(profile.args[0])!=="AREA"||v.real(profile.args[3])!==l||v.real(profile.args[4])!==w||solid.args[3].kind!=="real")fail();
 const pp=get(v.reference(profile.args[2]),"IFCAXIS2PLACEMENT2D",2),sp=get(v.reference(solid.args[1]),"IFCAXIS2PLACEMENT3D",3),center=get(v.reference(pp.args[0]),"IFCCARTESIANPOINT",1),centerRaw=pointRaw(center);if(!equal(multiply(centerRaw[0],"2."),length)||!zero(centerRaw[1])||JSON.stringify(coordinates(center))!==JSON.stringify([l/2,0])||!v.unset(pp.args[1])||JSON.stringify(coordinates(get(v.reference(sp.args[0]),"IFCCARTESIANPOINT",1)))!=="[0,0,0]"||!v.unset(sp.args[1])||!v.unset(sp.args[2]))fail();
 const origin=v.reference(sp.args[0]);if(origin===undefined||[0,1,2].some(i=>!zero(raw(origin,0,i))))fail();
 for(const [id,owner] of [[shape.id,wall.id],[axis.id,shape.id],[body.id,shape.id],[line.id,axis.id],[solid.id,body.id],[profile.id,solid.id]])only(id,owner);
 const owners=(incoming.get(product)??[]).map(id=>entities.get(id));if(owners.some(e=>!e||!["IFCRELCONTAINEDINSPATIALSTRUCTURE","IFCRELDEFINESBYTYPE","IFCRELASSOCIATESMATERIAL","IFCRELDEFINESBYPROPERTIES"].includes(e.name)))fail();
 const wallTypes=owners.filter(e=>e.name==="IFCRELDEFINESBYTYPE");if(wallTypes.length>1)fail();if(wallTypes.length){protectedIds.add(wallTypes[0].id);const type=get(v.reference(wallTypes[0].args[5]),"IFCWALLTYPE",10),sets=v.aggregate(type.args[5]);if(sets)for(const item of sets){const p=get(v.reference(item),"IFCPROPERTYSET",5),items=v.aggregate(p.args[4]);if(!items)fail();for(const item of items){const property=get(v.reference(item),"IFCPROPERTYSINGLEVALUE",4),typed=v.typed(property.args[2]);if(!typed||!["IFCLABEL","IFCTEXT","IFCIDENTIFIER","IFCBOOLEAN","IFCLOGICAL"].includes(typed.name))fail()}}}
 const qrels=owners.filter(e=>e.name==="IFCRELDEFINESBYPROPERTIES");if(qrels.length!==1||one(qrels[0].args[4])!==product)fail();const rel=qrels[0],set=get(v.reference(rel.args[5]),"IFCELEMENTQUANTITY",6);protectedIds.add(rel.id);only(set.id,rel.id);
 if(v.text(set.args[2])!=="Qto_WallBaseQuantities")fail();const qvalues=v.aggregate(set.args[5]);if(!qvalues||qvalues.length!==8)fail();const quantities=qvalues.map((x:any)=>entities.get(v.reference(x)!));const names=["Length","Width","Height","GrossFootprintArea","GrossSideArea","NetSideArea","GrossVolume","NetVolume"],types=["IFCQUANTITYLENGTH","IFCQUANTITYLENGTH","IFCQUANTITYLENGTH","IFCQUANTITYAREA","IFCQUANTITYAREA","IFCQUANTITYAREA","IFCQUANTITYVOLUME","IFCQUANTITYVOLUME"];
 for(let i=0;i<8;i++){const q=quantities[i];if(!q||q.name!==types[i]||q.args.length!==5||v.text(q.args[0])!==names[i]||!v.unset(q.args[2])||q.args[3].kind!=="real"||!v.unset(q.args[4]))fail();protectedIds.add(q.id);only(q.id,set.id)}
 if(!equal(raw(quantities[0].id,3),length)||!equal(raw(quantities[1].id,3),width))fail();
 const material=owners.filter(e=>e.name==="IFCRELASSOCIATESMATERIAL");if(material.length>1)fail();if(material.length){const r=material[0];if(one(r.args[4])!==product)fail();protectedIds.add(r.id);const usage=get(v.reference(r.args[5]),"IFCMATERIALLAYERSETUSAGE",5),layers=get(v.reference(usage.args[0]),"IFCMATERIALLAYERSET",3),layer=get(one(layers.args[0]),"IFCMATERIALLAYER",7);if(v.enumeration(usage.args[1])!=="AXIS2"||v.enumeration(usage.args[2])!=="NEGATIVE"||v.real(usage.args[3])!==w/2||!v.unset(usage.args[4])||v.real(layer.args[1])!==w||!equal(raw(layer.id,1),width)||!equal(multiply(raw(usage.id,3),"2."),width))fail();only(usage.id,r.id)}
 const units={} as Record<"length"|"area"|"volume",bigint>,scales={} as Record<"length"|"area"|"volume",number>;let projectId:bigint|undefined;for(const dimension of ["length","area","volume"] as const){const unit=await proveIfc4ProjectMeasureUnit(graph,dimension,"source",()=>"source",control.signal,control.yieldControl,control.progress);if((dimension==="length"?![0,-3].includes(unit.scale10):unit.scale10!==0)||projectId!==undefined&&unit.project!==projectId)fail();projectId=unit.project;units[dimension]=unit.unit;scales[dimension]=unit.scale10}const project=get(projectId,"IFCPROJECT",9),assignment=get(v.reference(project.args[8]),"IFCUNITASSIGNMENT",1);
 if(!equal(raw(quantities[3].id,3),scales.length===-3?multiply(multiply(length,width),"0.000001"):multiply(length,width)))fail();
 const closure=[v.reference(wall.args[5]),v.reference(bc.args[6]),assignment.id],visited=new Set<bigint>();while(closure.length){const id=closure.pop();if(id===undefined||visited.has(id))continue;const entity=entities.get(id);if(!entity)fail();visited.add(id);protectedIds.add(id);const stack=[...entity.args];while(stack.length){const item:any=stack.pop(),ref=v.reference(item),children=v.aggregate(item)??v.typed(item)?.items;if(ref!==undefined)closure.push(ref);if(children)stack.push(...children);await step()}await step()}
 const scene=projectSelected(product,graph,{work:100000,vertices:256,triangles:512,depth:64},({work,budget}:any)=>{control.signal.throwIfAborted();control.progress("rail-depth-geometry",work,budget);return "continue"});if(scene.status!=="complete"||scene.issues.length!==1||scene.issues[0].entity!==axis.id||scene.issues[0].reason!=="non-body-representation-skipped"||scene.meshes.length!==1||scene.meshes[0].representation!==body.id||scene.meshes[0].triangles.length!==12||scene.meshes[0].vertices.some((p:number[])=>p.some(n=>!Number.isFinite(n))))fail();for(const triangle of scene.meshes[0].triangles){const [a,b,c]=triangle.map((i:number)=>scene.meshes[0].vertices[i]);if(!a||!b||!c)fail();const x=b.map((n:number,i:number)=>n-a[i]),y=c.map((n:number,i:number)=>n-a[i]);if(!(Math.hypot(x[1]*y[2]-x[2]*y[1],x[2]*y[0]-x[0]*y[2],x[0]*y[1]-x[1]*y[0])>0))fail()}
 return {solid:solid.id,representation:body.id,axis:axis.id,quantities,quantityValues:quantities.map((q:any)=>raw(q.id,3)),protectedIds:[...protectedIds],scene,length,width,units,scales};
}
/** 🧱 Plan an IFC4 rectangular wall depth and its five dependent quantities. */
export async function planRailDepth(source:string,product:bigint,value:string,control:Control){
 if(typeof product!=="bigint"||product<1n||source.length>100000||source.length<1||!/^\+?\d+\.\d*(?:[Ee][+-]?\d+)?$/.test(value))fail();decimal(value);control.signal.throwIfAborted();
 for(let i=0;i<source.length;i+=4096){control.signal.throwIfAborted();control.progress("rail-depth-proof",i,source.length);await control.yieldControl()}
 const records=await scanSource(source,control),proof=await prove(source,product,control,records),next=values(value,proof.length,proof.width,proof.scales.length),ids=[proof.solid,...[2,4,5,6,7].map(i=>proof.quantities[i].id as bigint)];
 const fields:Field[]=ids.map((id,i)=>{const span=records.get(id)?.values.get("3");if(!span)fail();return {id,before:span.raw,after:next[i],start:span.start,end:span.end}});
 const expected=values(fields[0].before,proof.length,proof.width,proof.scales.length);if(fields.some((f,i)=>!equal(f.before,expected[i])))fail();
 control.signal.throwIfAborted();return {before:source,after:splice(source,fields,"after"),fields,solid:proof.solid,representation:proof.representation,axis:proof.axis,quantityIds:proof.quantities.map((q:any)=>q.id as bigint),quantityValues:proof.quantityValues,protectedIds:proof.protectedIds,units:proof.units,scales:proof.scales,scene:proof.scene};
}
