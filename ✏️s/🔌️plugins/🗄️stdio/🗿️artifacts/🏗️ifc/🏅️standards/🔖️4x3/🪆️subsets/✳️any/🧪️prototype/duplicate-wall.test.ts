import { expect,test } from "bun:test";
import Ajv from "ajv/dist/2020";
import { readFile } from "node:fs/promises";
import cases from "./duplicate-wall-cases.json";
import schema from "./duplicate-wall.schema.json";
import wallCases from "../🧬️schema/🏗️authoring/wall-cases.json";
import { createIfc4x3WallDiff } from "../🧬️schema/🏗️authoring/wall.ts";
import { applyIfcDiff,inverseIfcDiff } from "../🧬️schema/🔺️diff/🟦️.ts";
import { parseIfc4x3Step,ifcReal } from "../🚪️io/step.ts";
import { extractIfc4x3Triangles,IfcGeometryGraph } from "../🚪️io/geometry.ts";
import { inspectLocalPlacement } from "./local-placement.ts";
import { inspectExtrusionDepth } from "./extrusion.ts";
import { duplicateIfc4x3WallDiff } from "./duplicate-wall.ts";
const source=async()=>{
 const blank=await parseIfc4x3Step(await readFile(new URL("../✏️editor/blank.ifc",import.meta.url),"utf8"));
 return applyIfcDiff(blank,createIfc4x3WallDiff(blank,{...wallCases,firstId:BigInt(wallCases.firstId)}));
};
const wallId=(snapshot:Awaited<ReturnType<typeof source>>)=>snapshot.entities.find(e=>e.name==="IFCWALL")!.id;
test("duplicate wall neutral command has a closed schema",()=>{
 const validate=new Ajv({strict:true}).compile(schema);
 expect(validate(cases)).toBe(true);expect(validate({...cases,extra:true})).toBe(false);
});
test("duplicate preserves source and creates independent placement and direct extrusion",async()=>{
 const original=await source(),before=structuredClone(original),id=wallId(original),diff=await duplicateIfc4x3WallDiff(original,{wallId:id,...cases}),copy=applyIfcDiff(original,diff);
 expect(original).toEqual(before);
 expect(diff.entities?.added).toHaveLength(7);
 expect(diff.entities?.modified).toHaveLength(1);
 const walls=copy.entities.filter(e=>e.name==="IFCWALL");expect(walls).toHaveLength(2);
 const duplicate=walls.find(e=>e.id!==id)!;
 const first=await inspectLocalPlacement(copy,id,{}),second=await inspectLocalPlacement(copy,duplicate.id,{});
 expect(first).toBeDefined();expect(second).toBeDefined();
 expect(second!.coordinates[0]-first!.coordinates[0]).toBe(cases.offset.x);
 expect(second!.coordinates[1]-first!.coordinates[1]).toBe(cases.offset.y);
 const graph=(await IfcGeometryGraph.capture(copy)).artifact!;
 const item=(wall:any)=>{const shape=graph.ref(wall.args[6]),representation=graph.ref((shape.args[2] as any).value[0]);return graph.ref((representation.args[3] as any).value[0]);};
 const oldItem=item(walls.find(e=>e.id===id)!),newItem=item(duplicate);
 expect(oldItem.id).not.toBe(newItem.id);
 expect(await inspectExtrusionDepth(copy,id,oldItem.id,{})).toBeDefined();
 expect(await inspectExtrusionDepth(copy,duplicate.id,newItem.id,{})).toBeDefined();
 expect(oldItem.args[0]).toEqual(newItem.args[0]);
 expect(applyIfcDiff(copy,inverseIfcDiff(original,diff))).toEqual(before);
});
test("ambiguous ownership and invalid input refuse without mutation",async()=>{
 const original=await source(),id=wallId(original);
 await expect(duplicateIfc4x3WallDiff(original,{wallId:id,...cases,offset:{x:Infinity,y:0}})).rejects.toThrow();
 await expect(duplicateIfc4x3WallDiff(original,{wallId:id,...cases,guid:(original.entities.find(e=>e.id===id)!.args[0] as any).value})).rejects.toThrow();
 const shared=structuredClone(original),wall=structuredClone(shared.entities.find(e=>e.id===id)!);wall.id=999n;shared.entities.push(wall);
 await expect(duplicateIfc4x3WallDiff(shared,{wallId:id,...cases})).rejects.toThrow();
 const related=structuredClone(original);
 related.entities.push({id:999n,name:"IFCRELDEFINESBYPROPERTIES",complex:[],args:[{kind:"string",value:"0HHHHHHHHHHHHHHHHHHHHH"},{kind:"unset"},{kind:"unset"},{kind:"unset"},{kind:"aggregate",value:[{kind:"reference",value:id}]},{kind:"reference",value:id}]});
 await expect(duplicateIfc4x3WallDiff(related,{wallId:id,...cases})).rejects.toThrow();
});
test("duplicate scan is cancellable",async()=>{
 const original=await source(),controller=new AbortController();let reached=false;
 await expect(duplicateIfc4x3WallDiff(original,{wallId:wallId(original),...cases},{signal:controller.signal,progress:event=>{if(event.phase==="placement-entities"){reached=true;controller.abort();}}})).rejects.toThrow();
 expect(reached).toBe(true);
});

test("containment must use a spatial element and a unique set of products",async()=>{
 const original=await source(),id=wallId(original),project=original.entities.find(e=>e.name==="IFCPROJECT")!;
 const badStructure=structuredClone(original),containment=badStructure.entities.find(e=>e.name==="IFCRELCONTAINEDINSPATIALSTRUCTURE")!;
 containment.args[5]={kind:"reference",value:project.id};
 await expect(duplicateIfc4x3WallDiff(badStructure,{wallId:id,...cases})).rejects.toThrow("duplicate.containment");
 const badMember=structuredClone(original),related=badMember.entities.find(e=>e.name==="IFCRELCONTAINEDINSPATIALSTRUCTURE")!.args[4]!;
 if(related.kind!=="aggregate")throw Error("fixture");
 related.value.push({kind:"reference",value:project.id});
 await expect(duplicateIfc4x3WallDiff(badMember,{wallId:id,...cases})).rejects.toThrow("duplicate.containment");
});

test("unsupported or invalid rectangular extrusion profiles refuse before duplication",async()=>{
 const original=await source(),id=wallId(original),profile=original.entities.find(e=>e.name==="IFCRECTANGLEPROFILEDEF")!;
 profile.args[3]=ifcReal(0);
 await expect(duplicateIfc4x3WallDiff(original,{wallId:id,...cases})).rejects.toThrow();
});

test("independently editable duplicate admits the existing I-shape and indexed profile evaluators",async()=>{
 for(const [file,ids] of [["column-extruded-solid.ifc",[202n]],["beam-extruded-solid.ifc",[200n,201n,202n]]] as const){
  const original=await source(),id=wallId(original),fixture=await parseIfc4x3Step(await readFile(new URL("../🧪️fixtures/official/"+file,import.meta.url),"utf8"));
  for(const key of ids)original.entities.push(structuredClone(fixture.entities.find(entity=>entity.id===key)!));
  original.entities.find(entity=>entity.name==="IFCEXTRUDEDAREASOLID")!.args[0]={kind:"reference",value:202n};
  const change=await duplicateIfc4x3WallDiff(original,{wallId:id,...cases}),copy=applyIfcDiff(original,change),added=change.entities!.added!.find(row=>row.entity.name==="IFCWALL")!.entity.id;
  const result=await extractIfc4x3Triangles(copy);
  expect(result.artifact?.filter(mesh=>mesh.productId===id)).toHaveLength(1);
  expect(result.artifact?.filter(mesh=>mesh.productId===added)).toHaveLength(1);
 }
});
