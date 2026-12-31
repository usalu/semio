/** 🧭 Checks the original authored cap trim against an independent triangle oracle. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {Triangle,Vector3} from "three";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {readIfcAxisAlignedAdvancedCap} from "./ifc-axis-aligned-advanced-cap.ts";
import {readIfcStraightAdvancedBoundary} from "./ifc-straight-advanced-boundary.ts";

test("the two triangles cover sampled points of the original diamond trim and reject the lower face",async()=>{
  const bytes=await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc").arrayBuffer();
  expect(createHash("sha256").update(Buffer.from(bytes)).digest("hex")).toBe("c3c5b0e6f4d659cef6efe7725ff6023d22126e3c471601804b7462f166624161");
  const snapshot=await parseIfc4x3Step(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
  const graph=new Map(snapshot.entities.map(e=>[e.id,e])),lookup=(id:bigint)=>graph.get(id);
  const boundary=readIfcStraightAdvancedBoundary(lookup,115n);
  expect(boundary.edges.map(edge=>edge.id)).toEqual([65n,77n,73n,69n]);
  expect(boundary.edges.map(edge=>edge.curveId)).toEqual([64n,76n,72n,68n]);
  const cap=readIfcAxisAlignedAdvancedCap(lookup,115n);
  const vertices=cap.positions.map(p=>new Vector3(...p));
  const source=[[-0.683012701892219,-0.183012701892219,1],[0.183012701892219,-0.683012701892219,1],[0.683012701892219,0.183012701892219,1],[-0.183012701892219,0.683012701892219,1]];
  expect(cap.positions).toEqual(source);
  const triangles=cap.triangles.map(row=>new Triangle(...row.map(i=>vertices[i]!) as [Vector3,Vector3,Vector3]));
  expect(triangles).toHaveLength(2);
  expect(triangles.every(t=>t.getNormal(new Vector3()).equals(new Vector3(0,0,1)))).toBe(true);
  expect(Math.abs(triangles.reduce((sum,t)=>sum+t.getArea(),0)-1)).toBeLessThan(1e-14);
  for(let i=1;i<20;i++)for(let j=1;j<20;j++){
    const u=i/20,v=j/20,a=vertices[0]!,b=vertices[1]!,d=vertices[3]!;
    const p=a.clone().addScaledVector(b.clone().sub(a),u).addScaledVector(d.clone().sub(a),v);
    expect(triangles.some(t=>t.closestPointToPoint(p,new Vector3()).distanceTo(p)<1e-14)).toBe(true);
  }
  expect(()=>readIfcAxisAlignedAdvancedCap(lookup,104n)).toThrow("ifc.brep.edge-dimension");
});
