/** 🎚️ Compares authentic clamped cubic-linear IFC surfaces with Three.js NURBS evaluation. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import Ajv from "ajv";
import {Vector3,Vector4} from "three";
import {NURBSSurface} from "three/addons/curves/NURBSSurface.js";
import {parseIfc4x3Step,ifcNumber} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import type {IfcEntity,IfcValue} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import {admitIfcCubicLinearSurface} from "./ifc-cubic-linear-surface.ts";
import vector from "./ifc-cubic-linear-surface-cases.json";
import schema from "./ifc-cubic-linear-surface-cases.schema.json";

const source=await Bun.file(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc")).text();
const snapshot=await parseIfc4x3Step(source);
const graph=new Map(snapshot.entities.map(entity=>[entity.id,entity]));
const aggregate=(node:IfcValue|undefined)=>{
  if(node?.kind!=="aggregate")throw Error("Expected an authored control list");
  return node.value;
};
const linked=(node:IfcValue)=>{
  if(node.kind!=="reference")throw Error("Expected an authored control point reference");
  return graph.get(node.value)!;
};

test("four original patches preserve their parameter domains and source control nets",()=>{
  expect(new Ajv({strict:true}).validate(schema,vector)).toBe(true);
  expect(createHash("sha256").update(source).digest("hex")).toBe(vector.source);
  for(const record of vector.patches){
    const entity=graph.get(BigInt(record.id))!;
    const resolved=admitIfcCubicLinearSurface(id=>graph.get(id),entity.id);
    expect(resolved.domain).toEqual({u:record.u,v:record.v});
    const knots=(domain:number[],multiplicity:number)=>domain.flatMap(knot=>Array<number>(multiplicity).fill(knot));
    const controls=aggregate(entity.args[2]).map(row=>aggregate(row).map(reference=>{
      const coordinates=aggregate(linked(reference).args[0]).map(ifcNumber);
      return new Vector4(coordinates[0],coordinates[1],coordinates[2],1);
    }));
    const independent=new NURBSSurface(3,1,knots(record.u,4),knots(record.v,2),controls);
    for(const [u,v] of vector.samples){
      const parameter=(domain:number[],t:number)=>domain[0]!+(domain[1]!-domain[0]!)*t;
      const native=resolved.sample(parameter(record.u,u!),parameter(record.v,v!));
      const reference=new Vector3();
      independent.getPoint(u!,v!,reference);
      expect(Math.hypot(native[0]-reference.x,native[1]-reference.y,native[2]-reference.z)).toBeLessThan(1e-11);
    }
    const a=resolved.sample(record.u[0]!,record.v[0]!);
    const b=resolved.sample(record.u[1]!,record.v[1]!);
    expect(a).toEqual(controls[0]![0]!.toArray().slice(0,3));
    expect(b).toEqual(controls[3]![1]!.toArray().slice(0,3));
  }
});

test("inapplicable surfaces, unsafe knots, bad references and outside parameters fail",()=>{
  const base=graph.get(122n)!;
  const edited=(field:number,value:IfcValue):IfcEntity=>({...base,args:base.args.map((arg,index)=>index===field?value:arg)});
  const variants=[
    {...base,name:"IFCRATIONALBSPLINESURFACEWITHKNOTS"},
    edited(0,{kind:"integer",value:2n}),
    edited(7,{kind:"aggregate",value:[{kind:"integer",value:3n},{kind:"integer",value:3n}]}),
    edited(9,{kind:"aggregate",value:[{kind:"integer",value:2n},{kind:"integer",value:2n}]}),
    edited(4,{kind:"enum",value:"T"}),
    edited(2,{kind:"aggregate",value:[{kind:"reference",value:999n}]}),
  ];
  for(const variant of variants)expect(()=>admitIfcCubicLinearSurface(id=>id===base.id?variant:graph.get(id),base.id)).toThrow();
  expect(()=>admitIfcCubicLinearSurface(id=>id===123n?undefined:graph.get(id),base.id)).toThrow();
  const admitted=admitIfcCubicLinearSurface(id=>graph.get(id),base.id);
  for(const [u,v] of [[-1,3],[0,2],[Infinity,3],[0,NaN]])expect(()=>admitted.sample(u!,v!)).toThrow();
});
