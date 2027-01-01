/** 🧰 Shares one IFC ownership index across authored direct and mapped Body projections. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,largerSolidUpdates} from "./ifc-r401-larger-solid-source.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const geometry=dirname(planar),app=resolve(geometry,"../../🧪️prototype/app.ts"),world=resolve(geometry,"authored-solid-world.ts");
const previous="ffd835d6a4890b1c5bc8b48d0b38432703a5a6931a3751e85b4901a318e8782e";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🪪 Preserves representation ownership checks without revisiting the full source for each product. */
export async function bodyOwnerIndexUpdates(){
 const live=await Bun.file(world).text();
 const updates=hash(live)===previous?new Map<string,string>():await largerSolidUpdates();
 let source=updates.get(world)??live;
 assert.equal(hash(source),previous);
 source=once(source," const directOwners=new Set<bigint>();",` let ownership:ReturnType<typeof indexBodyOwners>|undefined;
 async function indexBodyOwners(){
  const productShapes=new Map<bigint,number>(),shapeRepresentations=new Map<bigint,number>(),
   mapRepresentations=new Map<bigint,number>(),typeMaps=new Map<bigint,number>(),
   aspectRepresentations=new Map<bigint,number>(),representationItems=new Map<bigint,number>();
  const add=(target:Map<bigint,number>,id:bigint)=>target.set(id,(target.get(id)??0)+1);
  const reference=(target:Map<bigint,number>,value:IfcValue|undefined)=>{
   if(value?.kind==="reference")add(target,value.value);
  };
  const references=(target:Map<bigint,number>,value:IfcValue|undefined)=>{
   if(value?.kind!=="aggregate")return;
   const ids=new Set<bigint>();
   for(const member of value.value)if(member.kind==="reference")ids.add(member.value);
   for(const id of ids)add(target,id);
  };
  if(snapshot.entities.length>IFC_SOLID_SOURCE_MAX_ENTITIES)throw Error("ifc.brep.cap-owner");
  for(const [index,entry] of snapshot.entities.entries()){
   if(index%128===0){await ifcCheckpoint(control,"certified-body-owners",index,snapshot.entities.length);guard();}
   const {name,args}=entry;
   if(ifcIsSubtype(name,"IFCPRODUCT"))reference(productShapes,args[6]);
   if(ifcIsSubtype(name,"IFCTYPEPRODUCT"))references(typeMaps,args[6]);
   if(name==="IFCPRODUCTDEFINITIONSHAPE")references(shapeRepresentations,args[2]);
   if(name==="IFCREPRESENTATIONMAP")reference(mapRepresentations,args[1]);
   if(name==="IFCSHAPEASPECT")references(aspectRepresentations,args[0]);
   if(name==="IFCSHAPEREPRESENTATION")references(representationItems,args[3]);
  }
  await ifcCheckpoint(control,"certified-body-owners",snapshot.entities.length,snapshot.entities.length);
  guard();
  return {productShapes,shapeRepresentations,mapRepresentations,typeMaps,aspectRepresentations,representationItems};
 }
 const owners=()=>ownership??=indexBodyOwners();`);
 const start=source.indexOf("   if(!directOwners.has(productId)){"),end=source.indexOf("    const direct=items.map(solidItem);",start);
 assert.ok(start>0&&end>start);
 source=source.slice(0,start)+`    const index=await owners();
    if(index.productShapes.get(shape.id)!==1||index.shapeRepresentations.get(representation.id)!==1||
       index.mapRepresentations.has(representation.id)||index.aspectRepresentations.has(representation.id))throw Error("ifc.brep.cap-owner");
`+source.slice(end);
 const a=source.indexOf('    if(graph.snapshot.entities.length>IFC_SOLID_SOURCE_MAX_ENTITIES)throw Error("ifc.brep.cap-mapping");');
 const b=source.indexOf('    item=solidItem(ifcAggregate(sourceRep.args[3])[0]);',a);
 assert.ok(a>0&&b>a);
 source=source.slice(0,a)+`    const index=await owners();
    if(index.typeMaps.get(map.id)!==1||index.mapRepresentations.get(sourceRep.id)!==1||
       index.representationItems.get(mapped.id)!==1||index.productShapes.get(shape.id)!==1||
       index.shapeRepresentations.get(representation.id)!==1||index.shapeRepresentations.has(sourceRep.id)||
       index.mapRepresentations.has(representation.id)||index.aspectRepresentations.has(representation.id)||
       index.aspectRepresentations.has(sourceRep.id)||graph.directStyle(mapped.id).kind!=="none"||
       !graph.indexedColoursFor(mapped.id).next().done)throw Error("ifc.brep.cap-mapping");
`+source.slice(b);
 updates.set(world,source);
 return updates;
}

if(import.meta.main){
 const updates=await bodyOwnerIndexUpdates(),root=dirname(app),source=updates.get(world)!;
 const plan=[{file:relative(process.cwd(),world),before:previous,after:hash(source),bytes:Buffer.byteLength(source)}];
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-body-owner-index",updates,plan,planFile:"ifc-standalone-r402-plan.json"});
}
