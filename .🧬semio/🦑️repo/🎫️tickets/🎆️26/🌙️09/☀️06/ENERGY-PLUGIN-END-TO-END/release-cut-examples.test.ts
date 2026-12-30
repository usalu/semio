import {expect, test} from "bun:test";
import roster from "./release-cut-examples.json" with {type:"json"};
import {releaseExampleFindings} from "./release-cut-examples.ts";

test("release examples refuse missing files, bad authored values and a weakened schema",async()=>{
  expect(roster.examples.length).toBe(14);
  expect(new Set(roster.examples).size).toBe(14);
  let schema: unknown={$id:roster.schemaId,type:"object",required:roster.requiredRootFields,properties:{air_system_designs:{type:"array"}},additionalProperties:false};
  let mode="ok";
  const read=async(path:string)=>{
    if(path.endsWith(roster.schema))return JSON.stringify(schema);
    if(mode==="missing" && path.includes("bestest-600/"))throw Error("missing fixture");
    if(mode==="invalid" && path.includes("bestest-600/"))return JSON.stringify({air_system_designs:"bad"});
    return JSON.stringify({air_system_designs:[]});
  };
  expect(await releaseExampleFindings("/fixture",read)).toEqual([]);
  mode="missing";expect((await releaseExampleFindings("/fixture",read)).join()).toContain("fixture cannot be read");
  mode="invalid";expect((await releaseExampleFindings("/fixture",read)).join()).toContain("must be array");
  mode="ok";schema={$id:roster.schemaId,type:"object",required:[],properties:{}};
  expect((await releaseExampleFindings("/fixture",read)).join()).toContain("required root fields");
});
