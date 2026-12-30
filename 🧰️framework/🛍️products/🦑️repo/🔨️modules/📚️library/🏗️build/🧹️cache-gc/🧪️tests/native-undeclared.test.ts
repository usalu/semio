/** 🛡️ Contract: no collection removes undeclared content in any root, image owners and ordinary entries alike; only a wholly empty folder tree past its age goes; a removal never follows a link and an unreadable mount census refuses a guard. Equals an independent SQLite model.
 * @see ./native-undeclared-oracle.py, ../🏃️runner/🟦️.ts */
import {existsSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {cacheRunnerPortsV1,cacheSnapshotHolderV1,collectCacheV1,removeCacheTreeV1} from "../🏃️runner/🟦️.ts";
import {readCacheLedgerV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {testPythonV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from "./native-undeclared.json" with {type:"json"};

const directory=(label:string):string=>{const root=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!root)throw Error("Native undeclared fixture directory required");mkdirSync(root,{recursive:true});return mkdtempSync(join(root,label));};

test("undeclared content stays in every root, only empty old folders go",async()=>{
 const workspace=directory("native-gc-"),base=join(workspace,".cache","b"),time=Date.now()+30*86400000;
 const purpose={en:"fixture",de:"fixture"},partitions={nx:{directory:".cache/b/n",capacityBytes:1073741824,maximumLogicalBytes:1073741824}};
 const root=(at:string)=>({directory:at,maximumBytes:1073741824,undeclaredUnusedAgeMs:1,undeclaredQuietMs:0,ignored:[]});
 const ledger=readCacheLedgerV1({version:1,roots:{repository:root("r/cache"),native:root(".cache"),rust:{...root(".r"),maximumBytes:0}},areas:[{id:"nx",root:"native",kind:"partition",directory:"b/n",partition:"nx",managed:{owner:"image"},recreate:"derived",writers:["w"],purpose}],retirements:[]},partitions);
 try{
  const at={mounted:join(base,"mounted"),detached:join(base,"detached"),sidecars:join(base,".native-birth-"+"a".repeat(32)+".jsonl"),nested:join(workspace,".cache","nested"),ordinary:join(workspace,".cache","ordinary"),sibling:join(base,"ordinary-sibling"),elsewhere:join(workspace,".r","ordinary"),"elsewhere-sibling":join(workspace,".r","b","ordinary-sibling"),empty:join(workspace,".cache","empty"),"elsewhere-empty":join(workspace,".r","empty")};
  for(const name of ["empty","elsewhere-empty"] as const)mkdirSync(join(at[name],"child"),{recursive:true});
  for(const name of ["mounted","detached"] as const){mkdirSync(join(at[name],"m"),{recursive:true});writeFileSync(join(at[name],"fixed.dmg"),"image");writeFileSync(join(at[name],"image.json"),"{}");}
  writeFileSync(at.sidecars,"{}\n");
  for(const name of ["nested","ordinary","sibling","elsewhere","elsewhere-sibling"] as const){mkdirSync(join(at[name],"child"),{recursive:true});writeFileSync(join(at[name],"child","file"),"x");}
  const ports=cacheRunnerPortsV1({signal:new AbortController().signal,now:()=>time,progress:async()=>{},exclusive:async()=>({release(){}}),alive:()=>false,sqliteFree:async()=>true,mountPoints:async()=>[]});
  await collectCacheV1(workspace,ledger,{dryRun:false,only:new Set(["undeclared"]),reclaimBytes:1073741824},ports,{language:"en",write:()=>{}},partitions);
  const actual=Object.fromEntries(Object.entries(at).map(([name,path])=>[name,existsSync(path)?"kept":"removed"]));
  expect(actual).toEqual(fixture.expected);
  const oracle=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"native-undeclared-oracle.py"),JSON.stringify(fixture.roles)],{encoding:"utf8",timeout:10000});expect(oracle.status,oracle.stderr).toBe(0);expect(actual).toEqual(JSON.parse(oracle.stdout));
 }finally{rmSync(workspace,{recursive:true,force:true});}
});

test("an unreadable mount census never releases an existing directory",async()=>{
 const unit=directory("native-census-");
 try{expect(await cacheSnapshotHolderV1(unit,{alive:()=>false,mountPoints:async()=>{throw Error("unavailable");}},false).catch(()=>"refused")).toMatch(/^(refused|mount:unavailable)$/u);}
 finally{rmSync(unit,{recursive:true,force:true});}
});

test("removing a tree unlinks a link inside it and never enters it",async()=>{
 if(process.platform==="win32")return;
 const root=directory("native-walk-"),unit=join(root,"unit"),outside=join(root,"outside");
 try{
  mkdirSync(join(unit,"child"),{recursive:true});mkdirSync(outside);writeFileSync(join(unit,"child","local"),"x");writeFileSync(join(outside,"sentinel"),"x");symlinkSync(outside,join(unit,"child","link"));
  await removeCacheTreeV1(unit,cacheRunnerPortsV1({signal:new AbortController().signal,now:Date.now,progress:async()=>{},exclusive:async()=>({release(){}})}),"fixture");
  expect(existsSync(unit)).toBe(false);expect(existsSync(join(outside,"sentinel"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
