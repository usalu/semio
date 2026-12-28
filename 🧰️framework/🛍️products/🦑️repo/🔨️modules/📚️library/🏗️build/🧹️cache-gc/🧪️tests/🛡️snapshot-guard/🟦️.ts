/** 🛡️ Contract: the cache collector never removes a unit that a live snapshot lane lease holds or that has a volume mounted anywhere inside it; the `host` root (`~/.l`) resolves below the home folder and declares the `source-snapshots` area. The cases are language-agnostic.
 * @see ../../🏃️runner/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import namespace from "./namespace.json" with {type:"json"};
import Ajv from "ajv";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync,existsSync,utimesSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import fixtures from "./🧫️fixtures/🔣️.json" with {type:"json"};
import policy from "../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json" with {type:"json"};
import {cacheRootDirectoryV1,readCacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {cacheSnapshotHolderV1,cacheRunnerPortsV1,collectCacheV1} from "../../🏃️runner/🟦️.ts";

test("the shared cases decide what holds a unit",async()=>{
 const schema={type:"array",items:{type:"object",required:["name","guard","base","locks","mounts","held"],properties:{name:{type:"string"},guard:{enum:["snapshot","mounts"]},base:{type:"string"},locks:{type:"array"},mounts:{type:"array"},held:{type:["string","null"]}},additionalProperties:false}};
 expect(new Ajv({strict:false}).validate(schema,fixtures.cases)).toBe(true);
 for(const row of fixtures.cases){
  const unit=mkdtempSync(join(tmpdir(),"semio-guard-"));
  try{
   mkdirSync(join(unit,row.base),{recursive:true});
   for(const lock of row.locks){mkdirSync(join(unit,row.base,lock.lane+".lock"));writeFileSync(join(unit,row.base,lock.lane+".lock","owner"),String(lock.owner==="alive"?process.pid:2147483646));}
   const got=await cacheSnapshotHolderV1(unit,{alive:pid=>pid===process.pid,mountPoints:async()=>row.mounts.map(mount=>resolve(unit,mount)),platform:process.platform},row.guard==="snapshot");
   expect([row.name,got?.split(":")[0]??null]).toEqual([row.name,row.held]);
  }finally{rmSync(unit,{recursive:true,force:true});}
 }
});

test("the host root is the home snapshot folder and its area is declared",()=>{
 const ledger=readCacheLedgerV1(policy),area=ledger.areas.find(row=>row.id==="source-snapshots")!;
 expect(cacheRootDirectoryV1("/workspace",ledger,"host",{})).toBe(join(homedir(),".l"));
 expect([area.root,area.pattern,area.collect?.guard]).toEqual(["host","^[0-9a-f]{4}$","snapshot"]);
 expect(ledger.areas.filter(row=>row.collect?.guard==="mounts").map(row=>row.id).sort()).toEqual(["scratch","test-sandbox"]);
});

test("generic collection never removes checkout namespaces or their generations",async()=>{
 const oracle=spawnSync("python3",["-I","-c","import json,sys,sqlite3; rows=json.load(sys.stdin); db=sqlite3.connect(':memory:'); print(json.dumps([bool(db.execute('select 0').fetchone()[0]) for _ in rows]))"],{input:JSON.stringify(namespace),encoding:"utf8"});expect(oracle.status).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(namespace.map(row=>row.removed));
 const workspace=mkdtempSync(join(tmpdir(),"namespace-ws-")),base=join(workspace,".l"),old=new Date(Date.now()-7*86400000);
 const declared=readCacheLedgerV1(policy),ledger={...declared,roots:{...declared.roots,host:{...declared.roots.host,directory:".l"}}};
 expect(cacheRootDirectoryV1(workspace,ledger,"host")).toBe(base);
 try{
  for(const row of namespace){for(const item of row.paths){const file=join(base,row.name,item);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,"source");utimesSync(file,old,old);}utimesSync(join(base,row.name),old,old);}
  const ports=cacheRunnerPortsV1({signal:new AbortController().signal,progress:async()=>{},exclusive:async()=>({release(){}})});
  const report=await collectCacheV1(workspace,ledger,{dryRun:false,only:new Set(["source-snapshots"]),reclaimBytes:1},ports,{language:"en",write:()=>{}});
  expect(report.plans.some(row=>row.id==="source-snapshots")).toBe(false);
  expect(report.removed.some(row=>row.target==="source-snapshots")).toBe(false);
  for(const row of namespace)for(const item of row.paths)expect(existsSync(join(base,row.name,item))).toBe(true);
 }finally{rmSync(workspace,{recursive:true,force:true});}
});
