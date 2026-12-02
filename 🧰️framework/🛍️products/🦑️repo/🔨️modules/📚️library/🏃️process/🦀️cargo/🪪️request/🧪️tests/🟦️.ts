import{test,expect}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import{cargoRequestIdentityV1}from"../🟦️.ts";
import{cargoTimingLedgerRowV1}from"../../⏱️timing/🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

/** 🪪️ A Cargo request is keyed by its subcommand and selectors only: launches sharing target, profile and features share a build key, flags after `--` never change a key, the keys ride on every timing row, and an independent Python derives the same keys from the same schema. */
const python=Bun.which("python3")??Bun.which("python");
test("request keys group builds, ignore pass-through flags, agree with the Python oracle and ride on the ledger row",()=>{
 const identities=fixture.cases.map(row=>cargoRequestIdentityV1(row.args));
 for(const row of identities)expect(row.buildKey).toMatch(/^[0-9a-f]{16}$/u),expect(row.requestKey).toMatch(/^[0-9a-f]{16}$/u);
 for(const[a,b]of fixture.sameBuild)expect(identities[a]!.buildKey).toBe(identities[b]!.buildKey),expect(identities[a]!.requestKey).not.toBe(identities[b]!.requestKey);
 for(const[a,b]of fixture.sameRequest)expect(identities[a]).toEqual(identities[b]!);
 expect(python,"an independent Python is required").toBeTruthy();
 const out=spawnSync(python!,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"..","🧬️schema","🔣️.json"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});expect(out.status,out.stderr).toBe(0);
 expect(JSON.parse(out.stdout)).toEqual(identities.map(row=>({...row})));
 const row=JSON.parse(cargoTimingLedgerRowV1(7,"cargo:build","graph","begin",1,0,identities[0]!));expect([row.build,row.request]).toEqual([identities[0]!.buildKey,identities[0]!.requestKey]);
 expect(JSON.parse(cargoTimingLedgerRowV1(7,"cargo:build","graph","begin",1,0)).request).toBeUndefined();
});
