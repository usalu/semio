/** 🪣️ Contract: a pass of the blob bound measures every referenced blob once and keeps what it measured (a `shed` between two passes or in the middle of one costs no second stat), and the referenced bytes it reports, the space the blobs take, equal the independent Python count over the same entries. */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {RemoteCacheStoreV1} from "../../🟦️.ts";
import {casSpaceTakenV1} from "../../../../🗄️cas/📏️space/🟦️.ts";
import {actionResultOfV1,bodyV1,sha256V1} from "../🧰️entries.ts";

const scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-pass-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const blobOf=(index:number)=>new TextEncoder().encode(`blob-${index}`),hashOf=(index:number)=>sha256V1(blobOf(index));
const seeded=(seed:number)=>()=>{seed=(Math.imul(seed,1103515245)+12345)>>>0;return seed/4294967296;};

test("a shed between passes and in the middle of one costs no second stat, and the referenced bytes equal the Python count",async()=>{
 const blobs=400,root=directory("host"),sizes:Record<string,number>={},touched:string[]=[];
 for(let at=0;at<blobs;at++){const hash=hashOf(at),size=1+(at*7)%13;writeFileSync(join(root,hash),"x".repeat(size));sizes[hash]=casSpaceTakenV1(statSync(join(root,hash)));}
 const host={root,policy:{holderCacheMs:1000} as never,objectPath:(hash:string)=>{touched.push(hash);return join(root,hash);},pin:async()=>{},has:async(hashes:readonly string[])=>hashes.map(()=>true),get:async()=>undefined};
 const store=await RemoteCacheStoreV1.open({identity:"pass",directory:directory("store"),host:host as never,maximumBytes:2**40,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:50,blobBoundBytes:()=>10**12,startupScan:"await"}),random=seeded(7),entries:string[][]=[];
 for(let at=0;at<600;at++){
  const picked=[...new Set(Array.from({length:1+Math.floor(random()*6)},()=>Math.floor(random()*blobs)))],result=actionResultOfV1(picked.map(blobOf));
  entries.push(picked.map(hashOf));
  await store.put("main","ac",sha256V1(new TextEncoder().encode(`entry-${at}`)),bodyV1(result),{mode:"replace",declaredLength:result.length});
 }
 await store.collect();
 const first=touched.length,run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle.py")],{input:JSON.stringify({entries,sizes}),encoding:"utf8"});
 expect(run.status).toBe(0);
 const oracle=JSON.parse(run.stdout) as {referencedBytes:number;distinct:number};
 expect(store.usage().blobs.referencedBytes).toBe(oracle.referencedBytes);
 expect(first).toBeGreaterThan(0);
 expect(first).toBeLessThanOrEqual(oracle.distinct);
 store.shed();await store.collect();
 const pass=store.collect();store.shed();await pass;
 store.shed();await store.collect();
 expect(touched.length).toBe(first);
 expect(store.usage().blobs.referencedBytes).toBe(oracle.referencedBytes);
},120000);
