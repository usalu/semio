import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
test("managed artifact verification keeps held source and rejects swaps without leaking mocks",()=>{
 const child=spawnSync(process.execPath,[join(import.meta.dir,"managed-artifact-verification-fixture.ts")],{cwd:process.cwd(),encoding:"utf8"});
 expect(child.status,child.stderr).toBe(0);
});
