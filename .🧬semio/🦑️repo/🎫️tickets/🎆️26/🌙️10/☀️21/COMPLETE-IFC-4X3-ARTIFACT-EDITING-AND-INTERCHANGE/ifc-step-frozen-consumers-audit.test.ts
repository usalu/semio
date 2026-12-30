import {test,expect} from "bun:test";
import {resolve} from "node:path";
import cases from "./ifc-grid-axis-authoring-cases.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step}=await import(root+"/🚪️io/step.ts"),{extractIfc4x3Triangles}=await import(root+"/🚪️io/geometry.ts"),{IfcEditHistory}=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts"),grid=await import(root+"/🧪️prototype/grid-axis-tags.ts"),{planIfc4x3SourceHistory,inspectIfc4x3Source,spliceIfc4x3SourceBlob}=await import(root+"/🧪️prototype/source-edits.ts");
test("a frozen parsed graph works for selected geometry and source edit history consumers",async()=>{
 const raw=await Bun.file(resolve(root,"🧪️fixtures/official/grid-placement.ifc")).text(),snapshot=await parseIfc4x3Step(raw);
 const stack:any[]=[snapshot];let count=0;
 while(stack.length){const value=stack.pop();if(!value||typeof value!=="object"||Object.isFrozen(value))continue;for(const child of Object.values(value))if(child&&typeof child==="object")stack.push(child);Object.freeze(value);count++}
 expect(count).toBeGreaterThan(500);
 const geometry=await extractIfc4x3Triangles(snapshot);expect(geometry.artifact?.length).toBeGreaterThan(0);
 const row=(await grid.inspectGridAxisTags(snapshot,BigInt(cases.grid),{})).find((r:any)=>r.axis===BigInt(cases.axis));
 const mutation=await grid.prepareGridAxisTag(snapshot,row,cases.proposed,{}),history=await IfcEditHistory.create(snapshot);
 await history.executeAsync(mutation,history.revision);
 const save=async()=>{const plan=await planIfc4x3SourceHistory(history,{}),edits=await inspectIfc4x3Source(raw,plan,{});return await (await spliceIfc4x3SourceBlob(new Blob([raw]),raw,edits,{})).text()};
 expect(await save()).toBe(raw.replace(cases.recordBefore,cases.recordAfter));
 await history.undoAsync(history.revision);expect(await save()).toBe(raw);
 await history.redoAsync(history.revision);expect(await save()).toBe(raw.replace(cases.recordBefore,cases.recordAfter));
 expect(Object.isFrozen(snapshot.entities[0])).toBe(true);
 expect(()=>{snapshot.entities[0]!.name="IFCUNRELATED"}).toThrow();
},30000);
