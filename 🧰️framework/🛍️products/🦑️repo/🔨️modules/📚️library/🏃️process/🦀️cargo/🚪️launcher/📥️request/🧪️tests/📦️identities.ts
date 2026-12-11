import {expect,test} from "bun:test";
import TOML from "@iarna/toml";
import {readFileSync} from "node:fs";
import {CargoTomlWorkspace,parseCargoToml} from "../../../../../🗂️workspaces/🦀️cargo/📖️toml/🟦️.ts";
import {CargoDiscoveryWorkspace} from "../../../../../🗂️workspaces/🦀️cargo/📁️physical/🟦️.ts";
import policy from "../../../../../🗂️workspaces/🦀️cargo/🎛️control/🚪️cli/🧩️entrypoint/🎛️policy/🔣️.json";
import fixture from "./📦️identities.json";

test("distinct Cargo request owners have distinct manifest identities",async()=>{
 const names:string[]=[];
 for(const row of fixture.cases){
  const source=readFileSync(new URL(row.manifest,import.meta.url),"utf8"),workspace=new CargoDiscoveryWorkspace(),deadline=performance.now()+60000;
  const parsed=await parseCargoToml(source,new CargoTomlWorkspace(workspace),{workspace,signal:new AbortController().signal,...policy.discovery,remainingMilliseconds:()=>deadline-performance.now(),onProgress:()=>{},yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))},row.manifest);
  expect(parsed).toEqual(TOML.parse(source));
  const name=(parsed.package as {name:string}).name;
  expect(name).toBe(row.name);
  names.push(name);
 }
 expect(new Set(names).size).toBe(fixture.cases.length);
});
