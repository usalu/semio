import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import cases from "./🧫️cases.json" with {type:"json"};
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {collectCasV1} from "../../🟦️.ts";
import {CAS_POLICY_V1} from "../../../🧬️schema/🟦️.ts";
import {ownProcessIdentityV1} from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {casBeatDueV1,casBeatEveryMillisecondsV1,casLockHolderStateV1} from "../🟦️.ts";
import {requirePinnedTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";

const oracle=():{holder:[string,boolean][];beat:boolean[];every:number[]}=>{
 const python=requirePinnedTestToolV1("python"),run=spawnSync(python,["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🧫️cases.json",import.meta.url))],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);
};

test("the lock holder judgment equals the independent Python oracle on every case",()=>{
 const expected=oracle();
 cases.holder.forEach((facts,index)=>{const got=casLockHolderStateV1(facts);expect([got.state,got.reclaim],JSON.stringify(facts)).toEqual(expected.holder[index]);});
});
test("a live holder that stopped beating is reclaimed, a beating one is not",()=>{
 expect(casLockHolderStateV1({known:true,alive:true,beatAgeMilliseconds:1142000,staleMilliseconds:300000})).toEqual({state:"stalled",reclaim:true});
 expect(casLockHolderStateV1({known:true,alive:true,beatAgeMilliseconds:1000,staleMilliseconds:300000})).toEqual({state:"live",reclaim:false});
});
test("the beat equals the independent Python oracle and a quarter of the stale bound keeps a live holder fresh",()=>{
 const expected=oracle();
 cases.beat.forEach((facts,index)=>expect(casBeatDueV1(facts),JSON.stringify(facts)).toBe(expected.beat[index]));
 cases.every.forEach((row,index)=>expect(casBeatEveryMillisecondsV1(row.stale)).toBe(expected.every[index]));
});

test("the collector takes over the lock of a live holder whose last beat is older than for the stale bound and respects one that moved",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"cas-stall-")),lock=join(root,"v1","gc.lock");
 try{
  mkdirSync(join(root,"v1"),{recursive:true});
  writeFileSync(lock,JSON.stringify({...ownProcessIdentityV1(),atMs:Date.now()}));
  expect((await collectCasV1({root,dryRun:true,policy:CAS_POLICY_V1})).status).toBe("locked");
  writeFileSync(lock,JSON.stringify({...ownProcessIdentityV1(),atMs:Date.now()-CAS_POLICY_V1.lockStaleMs-1000}));
  expect((await collectCasV1({root,dryRun:true,policy:CAS_POLICY_V1})).status).not.toBe("locked");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a live holder that keeps beating without progress is reclaimed, one whose progress moved is respected",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"cas-progress-")),lock=join(root,"v1","gc.lock"),now=Date.now();
 try{
  mkdirSync(join(root,"v1"),{recursive:true});
  writeFileSync(lock,JSON.stringify({...ownProcessIdentityV1(),atMs:now,progress:7,progressAtMs:now-1000}));
  expect((await collectCasV1({root,dryRun:true,policy:CAS_POLICY_V1})).status).toBe("locked");
  writeFileSync(lock,JSON.stringify({...ownProcessIdentityV1(),atMs:now,progress:7,progressAtMs:now-CAS_POLICY_V1.lockProgressStaleMs-1000}));
  expect((await collectCasV1({root,dryRun:true,policy:CAS_POLICY_V1})).status).not.toBe("locked");
 }finally{rmSync(root,{recursive:true,force:true});}
});
