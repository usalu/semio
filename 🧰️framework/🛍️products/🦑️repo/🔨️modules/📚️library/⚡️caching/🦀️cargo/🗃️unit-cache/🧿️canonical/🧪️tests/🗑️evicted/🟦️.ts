/** 🗑️ Contract: the host store's capacity eviction never takes an entry a live session leased, names the key of every entry it takes, and leaves the canonical record of the key (its crate hash) where it is, so a later compile of an evicted key is judged against the output the dependants were built on.
 * @see ../../../🧹️gc/🧪️tests/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync,existsSync,readdirSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {collectCasV1} from "../../../../../../🏗️build/🗄️cas/🧹️collector/🟦️.ts";
import {CAS_POLICY_V1,type CasPolicyV1} from "../../../../../../🏗️build/🗄️cas/🧬️schema/🟦️.ts";
import {resetCasHeldCacheV1} from "../../../../../../🏗️build/🗄️cas/🫂️holders/🟦️.ts";
import {pinDirectoryV1,pinUnitV1,publishUnitV1,readEvictionsV1} from "../../../💾️store/🟦️.ts";
import {judgeCanonicalV1,readCanonicalV1,recordCanonicalV1} from "../../🟦️.ts";

const made:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),"evicted-"+label+"-"));made.push(path);return path;};
afterAll(()=>{for(const path of made)rmSync(path,{recursive:true,force:true});});
const MIB=1024*1024,hex=(index:number)=>index.toString(16).padStart(64,"a");

test("a leased entry survives the capacity eviction, an unleased one leaves with its key named, and the canonical record of both stays",async()=>{
 const cas=directory("cas"),root=directory("root"),out=directory("out"),previous=process.env.SEMIO_CAS_ROOT;process.env.SEMIO_CAS_ROOT=cas;
 try{
  const keys=[0,1,2,3].map(hex),files=keys.map((_,index)=>{const rmeta=join(out,`lib${index}.rmeta`),dep=join(out,`u${index}.d`),source=join(out,`s${index}.rs`);const body=Buffer.alloc(MIB,index+1);body.writeUInt32BE(index+7,0);writeFileSync(rmeta,body);writeFileSync(source,`pub fn f${index}()->u32{${index}}\n`);writeFileSync(dep,`${out}/u${index}.d: ${source}\n`);return[rmeta,dep];});
  for(const [index,key] of keys.entries()){
   const entry=publishUnitV1(root,{key,crate:"c"+index,cwd:out,outDir:out,laneRoot:undefined,outputs:files[index]!,stdout:"",stderr:"",stampDirectory:undefined,createdMs:1000+index} as never);
   expect(entry,key).toBeDefined();
   expect(recordCanonicalV1(root,key,(index+1).toString(16).repeat(32).slice(0,32),"compiled",false)).toBe(true);
  }
  pinUnitV1(root,"g",keys[0]!);pinUnitV1(root,"g","not a key");
  expect(readFileSync(join(pinDirectoryV1(root),"g.jsonl"),"utf8")).toBe(keys[0]+"\n");
  const old=new Date(1_000_000);for(const shard of readdirSync(join(cas,"v1","o")))for(const object of readdirSync(join(cas,"v1","o",shard)))utimesSync(join(cas,"v1","o",shard,object),old,old);
  const policy:CasPolicyV1={...CAS_POLICY_V1,capBytes:3*MIB,holderProtectedShare:0,minAgeMs:0,areas:[],touchGranularityMs:0};
  resetCasHeldCacheV1();
  const result=await collectCasV1({root:cas,policy});
  const left=keys.filter(key=>existsSync(join(root,"e",key.slice(0,2),key)));
  expect(result.holders?.pinnedEntries,JSON.stringify(result.holders)).toBe(1);
  expect(left).toContain(keys[0]);expect(left.length).toBeLessThan(4);
  const gone=keys.filter(key=>!left.includes(key));
  expect(gone.length).toBeGreaterThan(0);
  const log=readFileSync(join(root,"y","evictions.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line) as {reason:string;unitKeys:string[];omittedUnitKeys:number});
  expect(log.flatMap(row=>row.unitKeys).sort()).toEqual([...gone].sort());expect(log.every(row=>row.reason==="capacity"&&row.omittedUnitKeys===0)).toBe(true);
  expect(readEvictionsV1(root).totals.capacity).toBe(gone.length);
  for(const [index,key] of keys.entries()){
   expect(readCanonicalV1(root,key)?.svh,"the record of "+(left.includes(key)?"a kept":"an evicted")+" entry stays").toBe((index+1).toString(16).repeat(32).slice(0,32));
  }
  const evicted=gone[0]!;
  expect(judgeCanonicalV1(root,evicted,"f".repeat(32))).toMatchObject({state:"diverged"});
  expect(judgeCanonicalV1(root,evicted,readCanonicalV1(root,evicted)!.svh)).toMatchObject({state:"same"});
 }finally{if(previous===undefined)delete process.env.SEMIO_CAS_ROOT;else process.env.SEMIO_CAS_ROOT=previous;}
});
