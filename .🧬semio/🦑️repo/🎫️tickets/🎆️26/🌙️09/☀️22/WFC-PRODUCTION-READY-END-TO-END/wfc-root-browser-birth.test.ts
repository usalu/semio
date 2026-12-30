import {test,expect} from "bun:test";
import cases from "./wfc-root-browser-birth-cases.json" with {type:"json"};
import {rootCommandFreshCapabilitiesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🌱️birth/🟦️.ts";
test("root birth passes the exact browser selection to its real native owner",async()=>{
 for(const row of cases.cases){
  const run=()=>rootCommandFreshCapabilitiesV1(process.cwd(),row.args,{PATH:process.env.PATH,HOME:process.env.HOME});
  if(row.expect==="refused"){await expect(run()).rejects.toThrow();continue;}
  const value=await run() as {arguments?:readonly string[];buildMode?:string;native?:unknown};
  expect(value.arguments,row.name).toEqual(["repo",...row.args]);expect(value.buildMode,row.name).toBe(row.expect);expect(value.native,row.name).toBeDefined();
 }
});
