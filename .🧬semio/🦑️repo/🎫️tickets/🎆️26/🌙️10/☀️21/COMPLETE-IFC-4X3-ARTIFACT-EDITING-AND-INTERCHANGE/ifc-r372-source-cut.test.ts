/** 🧪 Proves the simulated R370 cut and R372 delta refuse mixed predecessors. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {candidateUpdates} from "./ifc-standalone-r370-portable.ts";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {planR372Delta} from "./ifc-r372-delta.ts";

const indexed=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/indexed-uv.ts");
const future=new Map(candidateUpdates);future.set(indexed,readR372Ordinary(indexed)!);
test("simulated exact R370 source produces only the two pinned R371b/R372 changes",async()=>{
 const base=captureR372Predecessor(path=>future.get(path));
 expect(base?.size).toBe(21);
 const plan=await planR372Delta(base!);
 expect(plan.files.map(row=>row.file.split("/").at(-1))).toEqual(["indexed-uv.ts","texture-compose.ts"]);
 expect(plan.files.map(row=>row.after)).toEqual(["e1916050135fb9b086eb7ee82885e541e8bf22f325b6db7ac28edc94bd4ec912","cc2c3b53fc3730365b7772db10a3e3add4832b9836a160a66a4fc6f7243004b2"]);
 expect(plan.updates.size).toBe(2);
});
test("source cut refuses changed, missing and reintroduced retired files",()=>{
 const altered=new Map(future);altered.set(indexed,altered.get(indexed)!+"\\n");
 expect(captureR372Predecessor(path=>altered.get(path))).toBeUndefined();
 altered.delete(indexed);
 expect(captureR372Predecessor(path=>altered.get(path))).toBeUndefined();
 const retired=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/ifc-axis-aligned-advanced-cap.ts");
 expect(captureR372Predecessor(path=>path===retired?"reintroduced":future.get(path))).toBeUndefined();
});
