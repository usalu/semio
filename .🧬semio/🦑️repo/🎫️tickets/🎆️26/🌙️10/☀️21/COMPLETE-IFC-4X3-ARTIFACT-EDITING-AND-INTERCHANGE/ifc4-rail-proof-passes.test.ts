/** ⏱️ Counts native whole-source passes through the actual IFC4 source owner. */
import {expect, test} from "bun:test";
import {dirname, resolve} from "node:path";
import specification from "./IFC4-RAIL-DEPTH-CASE.json";
import {railOwnerPath} from "./ifc4-rail-depth-transport.ts";

if (process.env.IFC_RAIL_PASSES_FIX === "1") {
  const {railPassUpdates} = await import("./ifc4-rail-proof-passes.ts");
  Bun.plugin({name:"rail-proof-passes",setup(builder) {
    for (const [path,contents] of railPassUpdates()) {
      const match = "^"+[...path].map(char=>".*+?^${}()|[]\\"
        .includes(char)?"\\"+char:char).join("")+"$";
      builder.onLoad({filter:new RegExp(match)},()=>({contents,loader:"ts",resolveDir:dirname(path)}));
    }
  }});
}
const {Ifc4NameOwner}=await import(railOwnerPath);

test("unrelated IFC4 properties skip wall proof and the first edit scans source once",async()=>{
  const text=await Bun.file(resolve(specification.fixture)).text();
  const {owner}=Ifc4NameOwner.openSource(text);
  const revision=owner.revision;
  const propertyPasses:number[]=[];
  const property=await owner.readProperties(revision,299n,"unrelated-door",(completed:number,total:number)=>{
    if (completed===0&&total===text.length) propertyPasses.push(completed);
  });
  const controlPasses:string[]=[];
  const control={
    signal:new AbortController().signal,
    yieldControl:async()=>{},
    progress:(phase:string,completed:number)=>{
      if (phase==="rail-depth-proof"&&completed===0) controlPasses.push(phase);
    },
  };
  const inspection=await owner.inspectWallDepth(revision,219n,control);
  expect(inspection.value).toBe("2.8");
  controlPasses.length=0;
  const prepared=await owner.prepareWallDepth(revision,{product:219n,value:"3.5"},control);
  expect(property.product).toBe(299n);
  expect(property.rows.length).toBeGreaterThan(0);
  expect({unrelatedProperty:propertyPasses.length,firstPreparation:controlPasses.length}).toEqual({unrelatedProperty:0,firstPreparation:1});
  if (!("token" in prepared)) throw Error("missing prepared token");
  const change=await owner.commitWallDepth(revision,prepared.token,control);
  expect(change.value).toBe("3.5");
});
