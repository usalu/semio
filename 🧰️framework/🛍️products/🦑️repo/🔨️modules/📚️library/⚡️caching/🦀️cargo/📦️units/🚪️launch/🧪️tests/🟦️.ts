import {expect,test} from "bun:test";
import Ajv from "ajv";
import {readRustUnitLaunchV1,rustUnitLaunchCommandV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

test("the literal Rust unit launch agrees with its contract and Bun shell",()=>{
 const accepts=new Ajv().compile(schema);
 for(const launch of fixture.launches){
  expect(accepts(launch)).toBe(true);
  const command=rustUnitLaunchCommandV1(launch), shell=Bun.spawnSync([process.execPath,"exec","printf '%s\\n' "+command]);
  expect(shell.exitCode).toBe(0);
  const argv=new TextDecoder().decode(shell.stdout).trimEnd().split("\n");
  expect(readRustUnitLaunchV1(command)).toEqual({launch,argv:argv.slice(1)});
  expect(readRustUnitLaunchV1(command+" -- stray")).toBeUndefined();
 }
 for(const refusal of fixture.refusals){
  expect(accepts(refusal)).toBe(false);
  expect(readRustUnitLaunchV1(rustUnitLaunchCommandV1(refusal))).toBeUndefined();
 }
});
