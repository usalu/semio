import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {casPinDirectoryV1,pinCasV1} from "../../🟦️.ts";
import cases from "./🔣️.json";

/** 🚧️ A holder's pin never covers more bytes than the bound it is written with: the oldest digests are kept, the newest are shed, an object that is not there costs nothing. */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const policy={leaseMaxMs:3_600_000,fanOutHexLength:2};

test("a pin written with a byte bound keeps the oldest prefix that fits, as an independent prefix sum does",async()=>{
 const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.kept));
 for(const row of cases){
  const root=mkdtempSync(join(tmpdir(),"pin-bound-"));scratch.push(root);
  const digests=row.sizes.map((_,index)=>createHash("sha256").update(row.name+index).digest("hex"));
  row.sizes.forEach((size,index)=>{if(size===0)return;const digest=digests[index]!,directory=join(root,"v1","o",digest.slice(0,2));mkdirSync(directory,{recursive:true});writeFileSync(join(directory,digest.slice(2)),Buffer.alloc(size));});
  await pinCasV1(root,policy,"unit-spool-test",digests,60_000,Date.now(),process.pid,undefined,row.limitBytes??undefined);
  const pinned=(JSON.parse(readFileSync(join(casPinDirectoryV1(root),"unit-spool-test.json"),"utf8")) as {digests:string[]}).digests;
  expect(new Set(pinned),row.name).toEqual(new Set(row.kept.map(index=>digests[index]!)));
 }
});
