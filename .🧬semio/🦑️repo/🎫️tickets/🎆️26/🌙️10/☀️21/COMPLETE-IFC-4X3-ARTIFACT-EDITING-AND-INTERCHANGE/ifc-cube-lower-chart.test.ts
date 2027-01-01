/** 🧪 Checks direct lower-curve chart interpretation against independent readers. */
import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {createRequire} from "node:module";
import Ajv from "ajv";
import {Vector2} from "three";
import {auditLowerChart} from "./ifc-cube-lower-chart.ts";
import cases from "./ifc-cube-lower-chart-case.json";
import schema from "./ifc-cube-lower-chart.schema.json";
const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc"),source=await Bun.file(path).text();
test("all four original 2D segments lie outside their adjacent native v domains",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const report=await auditLowerChart(source);expect(report).toHaveLength(4);expect(report.map(row=>row.gapNumerator)).toEqual(["25000000000000000","5000000000000000","5000000000000000","15000000000000000"]);expect(report.every(row=>row.denominator==="10000000000000000")).toBe(true);
 const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");expect((await Bun.file(resolve(pkg,"package.json")).json()).version).toBe("0.0.81");const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();const model=api.OpenModel(new TextEncoder().encode(source));
 try{for(const row of cases.rows){const face=api.GetLine(model,row.face),surface=api.GetLine(model,row.surface),edge=api.GetLine(model,row.edge),curve=api.GetLine(model,row.curve);expect(face.FaceSurface.value).toBe(row.surface);expect(edge.EdgeGeometry.value).toBe(row.curve);expect(surface.VKnots.map((n:any)=>n.value)).toEqual(row.uv);for(const ref of curve.Points){const coords=api.GetLine(model,ref.value).Coordinates.map((n:any)=>n.value),p=new Vector2(...coords as [number,number]);expect(p.y).toBeLessThan(row.uv[0])}}}finally{api.CloseModel(model);api.Dispose()}
 const c=new AbortController();c.abort();await expect(auditLowerChart(source,c.signal)).rejects.toThrow();await expect(auditLowerChart(source+" ",undefined)).rejects.toThrow();
});
