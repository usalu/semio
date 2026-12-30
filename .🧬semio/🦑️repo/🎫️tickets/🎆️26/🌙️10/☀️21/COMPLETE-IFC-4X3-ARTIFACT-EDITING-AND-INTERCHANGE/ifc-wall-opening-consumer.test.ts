import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import cases from "./ifc-wall-opening-author-cases.json";
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const { parseIfc4x3Step } = await import(root + "/🚪️io/step.ts");
const { validateIfc4x3Express } = await import(root + "/🧬️schema/⚖️validation/population.ts");
const { extractIfc4x3Triangles } = await import(root + "/🚪️io/geometry.ts");
function volume(mesh: any) {
  let total = 0;
  for (let i=0;i<mesh.indices.length;i+=3) {
    const [a,b,c]=mesh.indices.slice(i,i+3).map((id: number)=>mesh.positions[id]);
    total += (a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;
  }
  return Math.abs(total);
}
test("native host-local opening cuts the wall while preserving source", async () => {
  const snapshot = await parseIfc4x3Step(await readFile(new URL("./ifc-wall-opening-authored.ifc",import.meta.url),"utf8"));
  const before = structuredClone(snapshot);
  const validation = await validateIfc4x3Express(snapshot);
  expect([validation.complete,validation.valid,validation.diagnostics.length]).toEqual([true,true,0]);
  const result = await extractIfc4x3Triangles(snapshot,{batchSize:4096,booleanEvaluation:{maxWork:8_000_000}});
  const host = result.artifact?.filter((mesh: any)=>mesh.productId===21n) ?? [];
  expect(result.diagnostics.filter((d: any)=>d.code==="geometry.opening-subtraction")).toEqual([]);
  expect(host).toHaveLength(1);
  expect(volume(host[0])).toBeCloseTo(cases.opening.expectedHostVolume,8);
  expect(result.artifact?.some((mesh: any)=>mesh.productId===33n)).toBe(false);
  expect(snapshot).toEqual(before);
},30000);
