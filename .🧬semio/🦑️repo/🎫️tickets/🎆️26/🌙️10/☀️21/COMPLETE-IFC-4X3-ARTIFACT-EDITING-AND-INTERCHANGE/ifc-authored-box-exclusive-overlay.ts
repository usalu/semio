/** 🛡️ Requires exclusive direct selected representation ownership. */
import assert from "node:assert/strict";
import {planarWorldSource} from "./ifc-authored-planar-world-overlay.ts";
/** 🔒 Keeps identity-mapped admission and rejects a conflicting direct shape owner. */
export function exclusivePlanarWorldSource(){
 let s=planarWorldSource();const before='  if(ifcText(representation.args[2])==="AdvancedBrep")item=linked(items[0],"IFCADVANCEDBREP",1);';
 const after=`  if(ifcText(representation.args[2])==="AdvancedBrep"){
    if(graph.snapshot.entities.length>4096)throw Error("ifc.brep.cap-owner");let shapeOwners=0,representationOwners=0,mapOwners=0,aspectOwners=0;
    for(let i=0;i<graph.snapshot.entities.length;i++){if(i%128===0){await ifcCheckpoint(control,"cap-direct-owners",i,graph.snapshot.entities.length);guard()}const e=graph.snapshot.entities[i]!;
      if(ifcIsSubtype(e.name,"IFCPRODUCT")&&e.args[6]?.kind==="reference"&&e.args[6].value===shape.id)shapeOwners++;
      if(e.name==="IFCPRODUCTDEFINITIONSHAPE"&&e.args[2]?.kind==="aggregate"&&e.args[2].value.some(x=>x.kind==="reference"&&x.value===representation.id))representationOwners++;
      if(e.name==="IFCREPRESENTATIONMAP"&&e.args[1]?.kind==="reference"&&e.args[1].value===representation.id)mapOwners++;
      if(e.name==="IFCSHAPEASPECT"&&e.args[0]?.kind==="aggregate"&&e.args[0].value.some(x=>x.kind==="reference"&&x.value===representation.id))aspectOwners++;
    }
    if(shapeOwners!==1||representationOwners!==1||mapOwners!==0||aspectOwners!==0)throw Error("ifc.brep.cap-owner");item=linked(items[0],"IFCADVANCEDBREP",1);
  }`;
 assert.equal(s.split(before).length,2);s=s.replace(before,()=>after);
 const old="let typeOwners=0,mapOwners=0,itemOwners=0,shapeOwners=0;",next="let typeOwners=0,mapOwners=0,itemOwners=0,shapeOwners=0,outerOwners=0,sourceShapeOwners=0,outerMapOwners=0,aspectOwners=0;";assert.equal(s.split(old).length,2);s=s.replace(old,next);
 const scan='      if(ifcIsSubtype(e.name,"IFCTYPEPRODUCT")&&has(e.args[6],map.id))typeOwners++;',expanded=scan+`
      if(e.name==="IFCPRODUCTDEFINITIONSHAPE"){if(has(e.args[2],representation.id))outerOwners++;if(has(e.args[2],sourceRep.id))sourceShapeOwners++}
      if(e.name==="IFCREPRESENTATIONMAP"&&e.args[1]?.kind==="reference"&&e.args[1].value===representation.id)outerMapOwners++;
      if(e.name==="IFCSHAPEASPECT"&&(has(e.args[0],representation.id)||has(e.args[0],sourceRep.id)))aspectOwners++;`;assert.equal(s.split(scan).length,2);s=s.replace(scan,expanded);
 const condition="if(typeOwners!==1||mapOwners!==1||itemOwners!==1||shapeOwners!==1||",replacement="if(typeOwners!==1||mapOwners!==1||itemOwners!==1||shapeOwners!==1||outerOwners!==1||sourceShapeOwners!==0||outerMapOwners!==0||aspectOwners!==0||";assert.equal(s.split(condition).length,2);return s.replace(condition,replacement);
}
