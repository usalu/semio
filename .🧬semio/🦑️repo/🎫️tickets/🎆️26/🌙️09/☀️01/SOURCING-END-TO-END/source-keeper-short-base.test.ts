import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";

test("keeper reopens the authenticated fallback cut after preferred volume becomes available",()=>{
 const child=spawnSync(process.execPath,[join(import.meta.dir,"source-keeper-short-base-fixture.ts")],{cwd:process.cwd(),encoding:"utf8"});
 expect(child.status,child.stderr).toBe(0);
});

test("the checkout resolver rejects duplicate IDs in distinct candidate bases",()=>{
 const child=spawnSync(process.execPath,[join(import.meta.dir,"checkout-duplicate-base-fixture.ts")],{cwd:process.cwd(),encoding:"utf8"});
 expect(child.status,child.stderr).toBe(0);
});
