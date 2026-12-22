import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requirePinnedTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {leaseSealedV1,reclaimSealedModulesV1,sealStoreV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/pressure.json" with {type:"json"};

test("pressure estimates and retires only old inactive unselected wrapper snapshots",async()=>{
 const oracle=spawnSync(requirePinnedTestToolV1("python"),["-I","-c",`import json,sqlite3,sys
f=json.load(sys.stdin)
c=sqlite3.connect(":memory:")
c.execute("create table snapshots (id integer, age real, pinned integer, leased integer)")
c.executemany("insert into snapshots values (?,?,?,?)",[(i,r["ageHours"],r["pinned"],r["leased"]) for i,r in enumerate(f["snapshots"])])
q="select id from snapshots where age>=? and not pinned and not leased and id not in (select id from snapshots order by age limit ?) order by age desc"
print(json.dumps([r[0] for r in c.execute(q,(f["minimumIdleHours"],f["keepNewest"]))]))`],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(fixture.eligible);
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"seal-pressure-"));
 try{
  const store=sealStoreV1(root),now=Date.now(),digests=fixture.snapshots.map((_row,id)=>(id+1).toString(16).padStart(16,"0"));
  for(const [id,{ageHours,pinned,leased}] of fixture.snapshots.entries()){
   const digest=digests[id]!,directory=join(store,digest),at=(now-ageHours*3600000)/1000;
   mkdirSync(directory,{recursive:true});
   writeFileSync(join(directory,"main.ts"),"export const value = "+id+";\n");
   writeFileSync(join(directory,"sealed.json"),JSON.stringify({version:1,digest,entries:["main.ts"],files:1}));
   utimesSync(directory,at,at);
   if(pinned)writeFileSync(join(store,"pointer-"+digest+".json"),JSON.stringify({version:1,digest,entries:["main.ts"]}));
   if(leased)leaseSealedV1(root,digest,{nowMs:now});
  }
  const needBytes=16*1024*1024;
  const plan=await reclaimSealedModulesV1(root,{dryRun:true,needBytes});
  expect(plan.digestIds).toEqual(fixture.eligible.map(id=>digests[id]!));
  expect(plan.freedBytes).toBeGreaterThan(0);
  expect(digests.every(digest=>existsSync(join(store,digest)))).toBe(true);
  const first=plan.digestIds[0]!;
  let arrived:ReturnType<typeof leaseSealedV1>|undefined;
  const raced=await reclaimSealedModulesV1(root,{dryRun:false,needBytes,progress:()=>{arrived??=leaseSealedV1(root,first);}});
  expect(raced.digestIds).toEqual(plan.digestIds.slice(1));
  expect(existsSync(join(store,first))).toBe(true);
  arrived!.release();
  const applied=await reclaimSealedModulesV1(root,{dryRun:false,needBytes});
  expect(applied.digestIds).toEqual([first]);
  expect(raced.freedBytes+applied.freedBytes).toBe(plan.freedBytes);
  expect(digests.filter(digest=>!existsSync(join(store,digest)))).toEqual(plan.digestIds);
 }finally{rmSync(root,{recursive:true,force:true});}
});
