import { expect,test } from "bun:test";
import Ajv from "ajv/dist/2020";
import { readFile } from "node:fs/promises";
import cases from "./delete-occurrence-cases.json";
import schema from "./delete-occurrence.schema.json";
import wallCases from "../🧬️schema/🏗️authoring/wall-cases.json";
import { parseIfc4x3Step } from "../🚪️io/step.ts";
import { createIfc4x3WallDiff } from "../🧬️schema/🏗️authoring/wall.ts";
import { ifcAttributeDeclarations } from "../🧬️schema/📚️catalog/🟦️.ts";
import type { IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { applyIfcDiff,inverseIfcDiff } from "../🧬️schema/🔺️diff/🟦️.ts";
import { duplicateIfc4x3WallDiff } from "./duplicate-wall.ts";
import { deleteIfc4x3OccurrenceDiff } from "./delete-occurrence.ts";
const ref=(id:bigint):IfcValue=>({kind:"reference",value:id}),text=(value:string):IfcValue=>({kind:"string",value}),list=(ids:bigint[]):IfcValue=>({kind:"aggregate",value:ids.map(ref)});
const entity=(id:bigint,name:string,fields:Record<string,IfcValue>)=>({id,name,complex:[],args:ifcAttributeDeclarations(name)!.map(field=>fields[field.name]??(field.derived?{kind:"derived" as const}:{kind:"unset" as const}))});
const source=async()=>{const blank=await parseIfc4x3Step(await readFile(new URL("../✏️editor/blank.ifc",import.meta.url),"utf8"));return applyIfcDiff(blank,createIfc4x3WallDiff(blank,{...wallCases,firstId:BigInt(wallCases.firstId)}));};
const wallId=(snapshot:Awaited<ReturnType<typeof source>>)=>snapshot.entities.find(e=>e.name==="IFCWALL")!.id;
test("delete occurrence vectors have a closed schema",()=>expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true));
test("last contained wall removes its empty relation, preserves outbound records, and reverses",async()=>{
 const original=await source(),before=structuredClone(original),wall=wallId(original),containment=original.entities.find(e=>e.name==="IFCRELCONTAINEDINSPATIALSTRUCTURE")!;
 const change=await deleteIfc4x3OccurrenceDiff(original,wall),next=applyIfcDiff(original,change);
 expect(change.entities?.removed?.map(row=>row.id)).toEqual([wall,containment.id]);
 expect(next.entities.filter(e=>e.name==="IFCWALL")).toHaveLength(0);
 expect(next.entities.filter(e=>e.name==="IFCRELCONTAINEDINSPATIALSTRUCTURE")).toHaveLength(0);
 expect(next.entities.filter(e=>e.name==="IFCEXTRUDEDAREASOLID")).toHaveLength(1);
 expect(original).toEqual(before);expect(applyIfcDiff(next,inverseIfcDiff(original,change))).toEqual(before);
});
test("shared spatial, property, type, and material memberships lose only the target",async()=>{
 let original=await source();const target=wallId(original),copy=await duplicateIfc4x3WallDiff(original,{wallId:target,guid:cases.duplicateGuid,offset:cases.offset});
 original=applyIfcDiff(original,copy);const other=original.entities.find(e=>e.name==="IFCWALL"&&e.id!==target)!.id;
 const gid=(letter:string)=>"0"+letter.repeat(21);
 original.entities.push(entity(1000n,"IFCPROPERTYSINGLEVALUE",{Name:text("Value"),NominalValue:{kind:"typedValue",value:{name:"IFCLABEL",items:[text("A")]}}}));
 original.entities.push(entity(1001n,"IFCPROPERTYSET",{GlobalId:text(gid("A")),Name:text("Custom"),HasProperties:list([1000n])}));
 original.entities.push(entity(1002n,"IFCRELDEFINESBYPROPERTIES",{GlobalId:text(gid("B")),RelatedObjects:list([target,other]),RelatingPropertyDefinition:ref(1001n)}));
 original.entities.push(entity(1003n,"IFCWALLTYPE",{GlobalId:text(gid("C")),PredefinedType:{kind:"enum",value:"NOTDEFINED"}}));
 original.entities.push(entity(1004n,"IFCRELDEFINESBYTYPE",{GlobalId:text(gid("D")),RelatedObjects:list([target,other]),RelatingType:ref(1003n)}));
 original.entities.push(entity(1005n,"IFCMATERIAL",{Name:text("Material")}));
 original.entities.push(entity(1006n,"IFCRELASSOCIATESMATERIAL",{GlobalId:text(gid("E")),RelatedObjects:list([target,other]),RelatingMaterial:ref(1005n)}));
 const before=structuredClone(original),change=await deleteIfc4x3OccurrenceDiff(original,target),next=applyIfcDiff(original,change);
 expect(change.entities?.removed?.map(row=>row.id)).toEqual([target]);expect(change.entities?.modified).toHaveLength(4);
 for(const id of [1002n,1004n,1006n]){const rel=next.entities.find(e=>e.id===id)!;expect(rel.args[4]).toEqual(list([other]));}
 expect(next.entities.some(e=>e.id===1001n)).toBe(true);expect(next.entities.some(e=>e.id===1003n)).toBe(true);expect(next.entities.some(e=>e.id===1005n)).toBe(true);
 expect(applyIfcDiff(next,inverseIfcDiff(original,change))).toEqual(before);
});
test("unknown inbound dependencies and references to an emptied relation refuse",async()=>{
 const original=await source(),wall=wallId(original),relation=original.entities.find(e=>e.name==="IFCRELCONTAINEDINSPATIALSTRUCTURE")!;
 const connected=structuredClone(original);connected.entities.push(entity(1000n,"IFCRELCONNECTSELEMENTS",{GlobalId:text("0AAAAAAAAAAAAAAAAAAAAA"),RelatingElement:ref(wall),RelatedElement:ref(wall)}));
 await expect(deleteIfc4x3OccurrenceDiff(connected,wall)).rejects.toThrow();
 const referenced=structuredClone(original);referenced.entities.push(entity(1001n,"IFCPROPERTYREFERENCEVALUE",{Name:text("Unsupported"),PropertyReference:ref(relation.id)}));
 await expect(deleteIfc4x3OccurrenceDiff(referenced,wall)).rejects.toThrow();
});
test("capture and scan honor cancellation",async()=>{
 const original=await source(),controller=new AbortController();let reached=false;
 await expect(deleteIfc4x3OccurrenceDiff(original,wallId(original),{signal:controller.signal,progress:event=>{if(event.phase==="delete-entities"){reached=true;controller.abort();}}})).rejects.toThrow();
 expect(reached).toBe(true);
});
