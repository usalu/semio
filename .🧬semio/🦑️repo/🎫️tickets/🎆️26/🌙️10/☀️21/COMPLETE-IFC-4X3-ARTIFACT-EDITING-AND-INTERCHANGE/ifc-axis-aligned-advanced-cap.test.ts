/** 🟦 Checks an authored AdvancedFace cap without admitting its containing shell. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import Ajv from "ajv";
import {Triangle,Vector3} from "three";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import type {IfcEntity,IfcValue} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import {readIfcAxisAlignedAdvancedCap} from "./ifc-axis-aligned-advanced-cap.ts";
import vector from "./ifc-axis-aligned-advanced-cap-cases.json";
import schema from "./ifc-axis-aligned-advanced-cap-cases.schema.json";

const source=await Bun.file(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc")).text();
const graph=new Map((await parseIfc4x3Step(source)).entities.map(entity=>[entity.id,entity]));
const get=(id:bigint)=>graph.get(id);
function set(entity:IfcEntity,index:number,value:IfcValue):IfcEntity {
  return {...entity,args:entity.args.map((arg,i)=>i===index?value:arg)};
}

test("actual top cap triangulates on its declared IFC plane with outward orientation",()=>{
  expect(new Ajv({strict:true}).validate(schema,vector)).toBe(true);
  expect(createHash("sha256").update(source).digest("hex")).toBe(vector.source);
  const cap=readIfcAxisAlignedAdvancedCap(get,BigInt(vector.face));
  expect(cap.surfaceId).toBe(BigInt(vector.plane));
  expect(cap.triangles).toHaveLength(2);
  expect(cap.positions.every(point=>point[vector.axis]===vector.elevation)).toBe(true);
  let area=0;
  for(const triangle of cap.triangles){
    const [a,b,c]=triangle.map(index=>new Vector3(...cap.positions[index]!));
    const native=new Triangle(a,b,c);
    expect(native.getNormal(new Vector3()).distanceTo(new Vector3(...vector.normal))).toBe(0);
    area+=native.getArea();
  }
  expect(Math.abs(area-vector.area)).toBeLessThan(1e-14);
});

test("inconsistent plane, orientation or non-3D trim never emits a cap",()=>{
  for(const face of vector.refused)expect(()=>readIfcAxisAlignedAdvancedCap(get,BigInt(face))).toThrow();
  const flipped=set(graph.get(115n)!,2,{kind:"enum",value:"F"});
  expect(()=>readIfcAxisAlignedAdvancedCap(id=>id===115n?flipped:get(id),115n)).toThrow("ifc.brep.cap-orientation");
  const origin=graph.get(113n)!,p=origin.args[0];
  if(p?.kind!=="aggregate")throw Error("Expected plane origin");
  const displaced=set(origin,0,{kind:"aggregate",value:[p.value[0]!,p.value[1]!,{kind:"integer",value:0n}]});
  expect(()=>readIfcAxisAlignedAdvancedCap(id=>id===113n?displaced:get(id),115n)).toThrow("ifc.brep.cap-plane");
});
