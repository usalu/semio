/** 🌐 Composes a ticket-only owned world bridge for certified planar faces. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
export const worldPath=resolve(import.meta.dirname,"ifc-authored-cap-world.ts");
const once=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
/** 🔒 Preserves the existing direct owner, unit, style and placement checks. */
export function planarWorldSource(){
 let s=readFileSync(worldPath,"utf8");assert.equal(createHash("sha256").update(s).digest("hex"),"60e0aa3bc5eeaca0cf04a9402a70f7fab30c16a7dd5648058c19bd90d4160928");
 s=once(s,'import { readIfcAxisAlignedAdvancedCap } from "./ifc-axis-aligned-advanced-cap.ts";','import { authoredPlanarMesh } from "./ifc-authored-planar-mesh.ts";');
 s=once(s,'type Options = { signal: AbortSignal; current: () => void; progress?: IfcIoControl["progress"] };','type Options = { signal: AbortSignal; current: () => void; progress?: IfcIoControl["progress"]; axes:{axis:number;transverse:number;plane:number} };');

 s=once(s,'import { parseIfc4x3Step, type IfcIoControl }','import { parseIfc4x3Step, ifcCheckpoint, type IfcIoControl }');
 s=once(s,`  if (ifcText(representation.args[1]) !== "Body" || ifcText(representation.args[2]) !== "AdvancedBrep" || items.length !== 1) {
    throw Error("ifc.brep.cap-owner");
  }
  const item = linked(items[0], "IFCADVANCEDBREP", 1);`,`  if (ifcText(representation.args[1]) !== "Body" || items.length !== 1) throw Error("ifc.brep.cap-owner");
  let item;
  if(ifcText(representation.args[2])==="AdvancedBrep")item=linked(items[0],"IFCADVANCEDBREP",1);
  else if(ifcText(representation.args[2])==="MappedRepresentation"){
    const mapped=linked(items[0],"IFCMAPPEDITEM",2),map=linked(mapped.args[0],"IFCREPRESENTATIONMAP",2),target=linked(mapped.args[1],"IFCCARTESIANTRANSFORMATIONOPERATOR3D",5),origin=linked(map.args[0],"IFCAXIS2PLACEMENT3D",3),sourceRep=linked(map.args[1],"IFCSHAPEREPRESENTATION",4);
    if(ifcText(sourceRep.args[1])!=="Body"||ifcText(sourceRep.args[2])!=="AdvancedBrep"||sourceRep.args[0]?.kind!=="reference"||representation.args[0]?.kind!=="reference"||sourceRep.args[0].value!==representation.args[0].value||ifcAggregate(sourceRep.args[3]).length!==1)throw Error("ifc.brep.cap-mapping");
    if(origin.args[1]?.kind!=="unset"||origin.args[2]?.kind!=="unset"||target.args[0]?.kind!=="unset"||target.args[1]?.kind!=="unset"||target.args[4]?.kind!=="unset"||origin.args[0]?.kind!=="reference"||target.args[2]?.kind!=="reference")throw Error("ifc.brep.cap-mapping");
    const rows=source.split(/\\r?\\n/),start=rows.findIndex(x=>x.trim().toUpperCase()==="DATA;"),end=rows.findIndex((x,i)=>i>start&&x.trim().toUpperCase()==="ENDSEC;");if(start<0||end<0||source.includes("/*")||source.includes("*/"))throw Error("ifc.brep.cap-mapping");
    const exact=(id:bigint)=>{const a=rows.slice(start+1,end).filter(x=>new RegExp("^\\s*#"+id+"\\s*=").test(x));if(a.length!==1)throw Error("ifc.brep.cap-mapping");return a[0]!.replace(/\\s+/g,"").toUpperCase()};
    const point=(id:bigint)=>{const line=exact(id),m=/^#[0-9]+=IFCCARTESIANPOINT\\(\\(([+-]?0(?:\\.0*)?),([+-]?0(?:\\.0*)?),([+-]?0(?:\\.0*)?)\\)\\);$/.exec(line);if(!m)throw Error("ifc.brep.cap-mapping")};
    point(origin.args[0].value);point(target.args[2].value);
    const op=exact(target.id),operator=/^#[0-9]+=IFCCARTESIANTRANSFORMATIONOPERATOR3D\\(\\$,\\$,#([0-9]+),(1(?:\\.0*)?),\\$\\);$/.exec(op);if(!operator||BigInt(operator[1]!)!==target.args[2].value)throw Error("ifc.brep.cap-mapping");
    if(graph.snapshot.entities.length>4096)throw Error("ifc.brep.cap-mapping");
    let typeOwners=0,mapOwners=0,itemOwners=0,shapeOwners=0;
    for(let i=0;i<graph.snapshot.entities.length;i++){if(i%128===0){await ifcCheckpoint(control,"cap-mapping-owners",i,graph.snapshot.entities.length);guard()}const e=graph.snapshot.entities[i]!,has=(v:IfcValue|undefined,id:bigint)=>v?.kind==="aggregate"&&v.value.some(x=>x.kind==="reference"&&x.value===id);
      if(ifcIsSubtype(e.name,"IFCTYPEPRODUCT")&&has(e.args[6],map.id))typeOwners++;
      if(e.name==="IFCREPRESENTATIONMAP"&&e.args[1]?.kind==="reference"&&e.args[1].value===sourceRep.id)mapOwners++;
      if(e.name==="IFCSHAPEREPRESENTATION"&&has(e.args[3],mapped.id))itemOwners++;
      if(ifcIsSubtype(e.name,"IFCPRODUCT")&&e.args[6]?.kind==="reference"&&e.args[6].value===shape.id)shapeOwners++;
    }
    if(typeOwners!==1||mapOwners!==1||itemOwners!==1||shapeOwners!==1||graph.directStyle(mapped.id).kind!=="none"||!graph.indexedColoursFor(mapped.id).next().done)throw Error("ifc.brep.cap-mapping");
    item=linked(ifcAggregate(sourceRep.args[3])[0],"IFCADVANCEDBREP",1);
  }else throw Error("ifc.brep.cap-owner");`);
 s=once(s,'  const cap = readIfcAxisAlignedAdvancedCap(id => graph.lookup(id), faceId);','  const localMesh=await authoredPlanarMesh(source,{face:faceId,...options.axes,signal});guard();\n  const cap={positions:localMesh.vertices,triangles:localMesh.triangles};');
 return s;
}
