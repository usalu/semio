import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import rows from "./cad-export-surface-cases.json";
import schema from "./cad-export-surface-schema.json";
import {inspectCadMesh,compareCadMeshes} from "./cad-export-geometry.ts";
const encode=(value:string)=>new TextEncoder().encode(value);
test("surface area rejects same-bounds replacement with SQLite oracle",()=>{
 expect(new Ajv().validate(schema,rows)).toBe(true);
 const db=new Database(":memory:");
 const witnesses=rows.map(row=>{
  const [a,b,c]=row.vertices; const u=b!.map((n,i)=>n-a![i]!),v=c!.map((n,i)=>n-a![i]!);
  const result=db.query("SELECT ((?2*?6-?3*?5)*(?2*?6-?3*?5)+(?3*?4-?1*?6)*(?3*?4-?1*?6)+(?1*?5-?2*?4)*(?1*?5-?2*?4))/4.0 AS area").get(...u,...v) as {area:number};
  expect(result.area).toBe(row.areaSquared);
  const obj=row.vertices.map(point=>`v ${point.join(" ")}`).join("\n")+"\nf 1 2 3\n";
  const witness=inspectCadMesh("OBJ",encode(obj));expect(witness.surfaceArea*witness.surfaceArea).toBeCloseTo(result.area,12);return witness;
 }); db.close();
 expect(witnesses[0]!.bounds).toEqual(witnesses[1]!.bounds);
 expect(()=>compareCadMeshes(witnesses[0]!,witnesses[1]!)).toThrow("surface area");
});
test("alternate coplanar diagonals and OBJ/STL f32 rounding preserve area",()=>{
 const a="v 0 0 0\nv 1.00000012 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3\nf 1 3 4\n";
 const stl=new Uint8Array(184), view=new DataView(stl.buffer);view.setUint32(80,2,true);
 const faces=[[0,0,0,1,0,0,0,1,0],[1,0,0,1,1,0,0,1,0]];
 for(const [index,face] of faces.entries())for(const [offset,value] of face.entries())view.setFloat32(84+index*50+12+offset*4,value,true);
 expect(()=>compareCadMeshes(inspectCadMesh("OBJ",encode(a)),inspectCadMesh("STL",stl))).not.toThrow();
});
