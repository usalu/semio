import { expect,test } from "bun:test";
import Ajv from "ajv/dist/2020";
import { readFile } from "node:fs/promises";
import { Matrix4,Vector3 } from "three";
import cases from "./local-rotation-cases.json";
import schema from "./local-rotation.schema.json";
import { parseIfc4x3Step,ifcReal } from "../🚪️io/step.ts";
import { IfcGeometryGraph } from "../🚪️io/geometry.ts";
import { applyIfcMutation,inverseIfcMutation } from "../🧬️schema/🧬️mutations/🟦️.ts";
import { rotateIfc4x3LocalPlacement } from "./local-rotation.ts";
const source=async()=>parseIfc4x3Step(await readFile(new URL("../📚️examples/🎬️demo/🏗️.ifc",import.meta.url),"utf8"));
const value=(n:number[])=>({kind:"aggregate" as const,value:n.map(ifcReal)});
const ref=(id:bigint)=>({kind:"reference" as const,value:id});
const axis=async(snapshot:Awaited<ReturnType<typeof source>>)=>{
 const graph=(await IfcGeometryGraph.capture(snapshot)).artifact!,product=graph.lookup(16n)!,local=graph.ref(product.args[5]),relative=local.args[1]!;
 return graph.axis(relative);
};
test("local rotation neutral vector is closed",()=>expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true));
test("tilted local frame rotates around its parent Z and preserves origin; private copies stabilize",async()=>{
 const original=await source();
 original.entities.find(e=>e.id===2n)!.args[0]=value(cases.axis);
 original.entities.find(e=>e.id===3n)!.args[0]=value(cases.reference);
 const before=structuredClone(original),frame=await axis(original),rotation=new Matrix4().makeRotationZ(cases.angleRadians);
 const expectedX=new Vector3(frame[0],frame[1],frame[2]).applyMatrix4(rotation),expectedZ=new Vector3(frame[8],frame[9],frame[10]).applyMatrix4(rotation);
 const mutation=await rotateIfc4x3LocalPlacement(original,16n,cases.angleRadians,{batchSize:128});
 expect(mutation).toBeDefined();
 const next=applyIfcMutation(original,mutation!),rotated=await axis(next);
 for(const [actual,expected] of [[rotated.slice(0,3),expectedX.toArray()],[rotated.slice(8,11),expectedZ.toArray()]] as const)for(let i=0;i<3;i++)expect(actual[i]).toBeCloseTo(expected[i]!,12);
 expect(rotated.slice(12,15)).toEqual(frame.slice(12,15));
 expect(applyIfcMutation(next,inverseIfcMutation(original,mutation!))).toEqual(before);
 expect(original).toEqual(before);
 const second=await rotateIfc4x3LocalPlacement(next,16n,cases.angleRadians,{batchSize:128});
 const twice=applyIfcMutation(next,second!);
 expect(twice.entities.length).toBe(next.entities.length);
});
test("default directions are materialized and shared occurrence placements refuse",async()=>{
 const snapshot=await source(),axisEntity=snapshot.entities.find(e=>e.id===4n)!;
 axisEntity.args[1]={kind:"unset"};axisEntity.args[2]={kind:"unset"};
 const mutation=await rotateIfc4x3LocalPlacement(snapshot,16n,cases.angleRadians);
 expect(mutation).toBeDefined();
 const result=await axis(applyIfcMutation(snapshot,mutation!));
 expect(result[0]).toBeCloseTo(0,12);expect(result[1]).toBeCloseTo(1,12);
 const shared=await source(),wall=structuredClone(shared.entities.find(e=>e.id===16n)!);wall.id=100n;wall.args[0]={kind:"string",value:"0CCCCCCCCCCCCCCCCCCCCC"};shared.entities.push(wall);
 expect(await rotateIfc4x3LocalPlacement(shared,16n,cases.angleRadians)).toBeUndefined();
 expect(await rotateIfc4x3LocalPlacement(shared,16n,0)).toBeUndefined();
 await expect(rotateIfc4x3LocalPlacement(shared,16n,Infinity)).rejects.toThrow("rotation.angle");
});

test("exclusive direction owners rotate in place and dependent placements refuse",async()=>{
 const snapshot=await source(),local=snapshot.entities.find(entity=>entity.id===9n)!;
 local.args[1]=ref(100n);
 snapshot.entities.push({id:100n,name:"IFCAXIS2PLACEMENT3D",args:[ref(1n),ref(101n),ref(102n)],complex:[]});
 snapshot.entities.push({id:101n,name:"IFCDIRECTION",args:[value([0,0,1])],complex:[]});
 snapshot.entities.push({id:102n,name:"IFCDIRECTION",args:[value([1,0,0])],complex:[]});
 const mutation=await rotateIfc4x3LocalPlacement(snapshot,16n,cases.angleRadians);
 expect(mutation?.mutation).toBe("applyDiff");
 if(mutation?.mutation!=="applyDiff")throw Error("mutation");
 expect(mutation.diff.entities?.added??[]).toHaveLength(0);
 expect(mutation.diff.entities?.modified?.map(row=>row.id)).toEqual([101n,102n]);
 const dependent=structuredClone(snapshot);
 dependent.entities.push({id:103n,name:"IFCLOCALPLACEMENT",args:[ref(9n),ref(100n)],complex:[]});
 expect(await rotateIfc4x3LocalPlacement(dependent,16n,cases.angleRadians)).toBeUndefined();
});
test("rotation observes cancellation during placement indexing",async()=>{
 const snapshot=await source(),controller=new AbortController();let reached=false;
 await expect(rotateIfc4x3LocalPlacement(snapshot,16n,cases.angleRadians,{signal:controller.signal,progress:event=>{
  if(event.phase==="placement-entities"){reached=true;controller.abort();}
 }})).rejects.toThrow();
 expect(reached).toBe(true);
});

test("connected and opening-attached occurrences cannot rotate independently",async()=>{
 const connected=await source();
 connected.entities.push({id:100n,name:"IFCRELCONNECTSELEMENTS",args:[{kind:"string",value:"0CCCCCCCCCCCCCCCCCCCCC"},{kind:"unset"},{kind:"unset"},{kind:"unset"},{kind:"unset"},ref(16n),ref(8n)],complex:[]});
 expect(await rotateIfc4x3LocalPlacement(connected,16n,cases.angleRadians)).toBeUndefined();
 const attached=await source();
 attached.entities.push({id:101n,name:"IFCRELVOIDSELEMENT",args:[{kind:"string",value:"0DDDDDDDDDDDDDDDDDDDDD"},{kind:"unset"},{kind:"unset"},{kind:"unset"},ref(16n),ref(8n)],complex:[]});
 expect(await rotateIfc4x3LocalPlacement(attached,16n,cases.angleRadians)).toBeUndefined();
});
