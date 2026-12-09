import{test,expect}from"bun:test";
import{readFileSync}from"node:fs";
import{join,resolve}from"node:path";

const root=resolve(import.meta.dir,"../../../../../../../../..");
const contracts=JSON.parse(readFileSync(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json"),"utf8")).generatorContracts as Record<string,{ownerPath:string;target?:string}>;
const generators=Object.entries(contracts).filter(([,contract])=>contract.target?.endsWith(":graph-generate"));

/** 🏷️ Every taxonomy graph generator runs TypeScript source, so owner admission must not observe the Cargo closure of its crate.
 * @see ../../../🕸️graph/📥️inference/🔎️owner-discovery/🟨️.mjs */
test("every taxonomy graph generator declares source execution with freshness observation",()=>{
 expect(generators.length).toBeGreaterThanOrEqual(9);
 for(const[id,contract]of generators){
  const target=JSON.parse(readFileSync(join(root,contract.ownerPath,"📋️project.json"),"utf8")).targets["graph-generate"];
  expect(target.metadata?.semio?.execution,id).toEqual({version:1,kind:"source"});
  expect(target.metadata?.semio?.sourceInputObservation,id).toBe("freshness");
 }
});
