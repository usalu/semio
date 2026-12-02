/** 🛡️ Contract: the cache collector never removes a unit that a live snapshot lane lease holds or that has a volume mounted anywhere inside it; the `host` root (`~/.l`) resolves below the home folder and declares the `source-snapshots` area. The cases are language-agnostic.
 * @see ../../🏃️runner/🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {join,resolve} from "node:path";
import fixtures from "./🧫️fixtures/🔣️.json" with {type:"json"};
import policy from "../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json" with {type:"json"};
import {cacheRootDirectoryV1,readCacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {cacheSnapshotHolderV1} from "../../🏃️runner/🟦️.ts";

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
 expect(cacheRootDirectoryV1("/workspace",ledger,"host")).toBe(join(homedir(),".l"));
 expect([area.root,area.pattern,area.collect?.guard]).toEqual(["host","^[0-9a-f]{4}$","snapshot"]);
 expect(ledger.areas.filter(row=>row.collect?.guard==="mounts").map(row=>row.id).sort()).toEqual(["scratch","test-sandbox"]);
});
