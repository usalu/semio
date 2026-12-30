import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step}=await import(root+"/🚪️io/step.ts");
const {extractIfc4x3Triangles}=await import(root+"/🚪️io/geometry.ts");
test("floor-level opening is a valid complete 1.98 m³ subtraction",async()=>{
 const snapshot=await parseIfc4x3Step(await readFile(new URL("./ifc-wall-opening-floor.ifc",import.meta.url),"utf8")),before=structuredClone(snapshot);
 const result=await extractIfc4x3Triangles(snapshot,{batchSize:4096,booleanEvaluation:{maxWork:8_000_000}});
 expect(result.diagnostics.filter((d:any)=>d.code==="geometry.opening-subtraction")).toEqual([]);
 const host=result.artifact?.filter((m:any)=>m.productId===21n)??[];expect(host).toHaveLength(1);
 const mesh=host[0];let volume=0;
 for(let i=0;i<mesh.indices.length;i+=3){const [a,b,c]=mesh.indices.slice(i,i+3).map((id:number)=>mesh.positions[id]);volume+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;}
 expect(Math.abs(volume)).toBeCloseTo(1.98,8);expect(result.artifact?.some((m:any)=>m.productId===33n)).toBe(false);expect(snapshot).toEqual(before);
},30000);
