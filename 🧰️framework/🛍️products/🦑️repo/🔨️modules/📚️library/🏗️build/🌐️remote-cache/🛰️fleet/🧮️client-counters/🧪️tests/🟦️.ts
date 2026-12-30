import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {REMOTE_CACHE_MISS_REASONS_V1} from "../../../🪦️dropped-keys/🟦️.ts";
import {foldRemoteCacheClientCountsV1,countRemoteCacheClientV1,classifyRemoteCacheRequestV1,readRemoteCacheClientGroupsV1,readRemoteCacheRefusalReasonsV1,remoteCacheClientDirectoryV1,REFUSING_STATUSES_V1,REMOTE_CACHE_REFUSAL_REASONS_V1,refusalReasonV1} from "../🟦️.ts";
import {METRICS_CATALOGUE_V1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts";
import {COUNTER_LEDGER_POLICY_V1,flushEventCountsV1} from "../../../../📈️counter-ledger/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py");
type HeaderCaseV1={miss?:string;refusal?:string};
const headersOf=(row:HeaderCaseV1)=>({miss:row.miss??null,refusal:row.refusal??null});

test("every answer of the vectors counts as the vectors say: 503, 507, 502, 504 and no answer are refusals, 400 and 500 are not counted, the status path is no cache access",()=>{
 for(const row of vectors.cases)expect({row,got:classifyRemoteCacheRequestV1(row.url,row.method,row.status,(row as {failure?:string}).failure,headersOf(row))??null}).toEqual({row,got:row.expected as never});
 expect([...REFUSING_STATUSES_V1].sort((left,right)=>left-right)).toEqual([0,401,403,429,502,503,504,507]);
});

test.skipIf(!python)("the classification equals an independent Python model on the vectors and on 2000 seeded requests",()=>{
 let seed=20261206;const next=()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};
 const paths=["/ac/D","/cas/D","/main/ac/D","/main/cas/D","/v1/cache/H","/main/v1/cache/H","/status","/v1/slots","/main/ac/x/y","/a/b/c/ac/D","/ac","/v1/cache"],methods=["GET","HEAD","PUT","POST","DELETE"],statuses=[0,200,201,204,400,401,403,404,409,422,429,499,500,502,503,504,507];
 const cases:{url:string;method:string;status:number;failure?:string;miss?:string;refusal?:string}[]=[...vectors.cases.map(({url,method,status,...rest})=>({url,method,status,...("failure" in rest?{failure:(rest as {failure:string}).failure}:{}),...("miss" in rest?{miss:(rest as {miss:string}).miss}:{}),...("refusal" in rest?{refusal:(rest as {refusal:string}).refusal}:{})}))];
 for(let count=0;count<2000;count++)cases.push({url:"http://c.example:6094"+paths[Math.floor(next()*paths.length)]!,method:methods[Math.floor(next()*methods.length)]!,status:statuses[Math.floor(next()*statuses.length)]!,...(next()<0.3?{failure:"TimeoutError"}:{}),...(next()<0.4?{miss:["new","evicted","stale","bogus"][Math.floor(next()*4)]!}:{}),...(next()<0.3?{refusal:["volume-healing","other"][Math.floor(next()*2)]!}:{})});
 const answer=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({cases})),stdout:"pipe",stderr:"pipe"});
 expect(new TextDecoder().decode(answer.stderr)).toBe("");
 const model=JSON.parse(new TextDecoder().decode(answer.stdout)).results as never[];
 expect(cases.map(row=>classifyRemoteCacheRequestV1(row.url,row.method,row.status,row.failure,headersOf(row))??null)).toEqual(model);
});

test("every refusing status has exactly one reason of the closed list and every reason is a metric with an English and a German text",()=>{
 for(const status of REFUSING_STATUSES_V1)expect(REMOTE_CACHE_REFUSAL_REASONS_V1).toContain(refusalReasonV1(status)!);
 expect(refusalReasonV1(200)).toBeUndefined();expect(refusalReasonV1(404)).toBeUndefined();
 expect(new Set([...REFUSING_STATUSES_V1].flatMap(status=>[refusalReasonV1(status,"TimeoutError"),refusalReasonV1(status,"TypeError"),refusalReasonV1(status,undefined,"volume-healing")]))).toEqual(new Set(REMOTE_CACHE_REFUSAL_REASONS_V1));
 for(const reason of REMOTE_CACHE_REFUSAL_REASONS_V1){
  const row=METRICS_CATALOGUE_V1.find(entry=>entry.id==="cache.refused."+reason);
  expect(row,reason).toBeDefined();expect(row!.label.en.length).toBeGreaterThan(0);expect(row!.label.de.length).toBeGreaterThan(0);
 }
 expect(METRICS_CATALOGUE_V1.find(entry=>entry.id==="cache.refused.other")).toBeDefined();
});

test("the miss reasons of the cache server are the metrics of the catalogue, each with an English and a German text, and the unclassified rest is `other`",()=>{
 for(const reason of [...REMOTE_CACHE_MISS_REASONS_V1,"other"]){
  const row=METRICS_CATALOGUE_V1.find(entry=>entry.id==="cache.remote.ac.miss."+reason);
  expect(row,reason).toBeDefined();expect(row!.label.en.length).toBeGreaterThan(0);expect(row!.label.de.length).toBeGreaterThan(0);expect(row!.label.en).not.toBe(row!.label.de);
 }
});

test("the grown count files of the client are folded at most once an interval and every group reads the same as before",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"client-fold-")),P=COUNTER_LEDGER_POLICY_V1;let at=1_000_000;
 try{
  mkdirSync(join(root,".git"),{recursive:true});const counts=remoteCacheClientDirectoryV1(root),hits=P.foldMinimumBytes*3;mkdirSync(counts,{recursive:true});
  writeFileSync(join(counts,"cas-hits"),"1".repeat(hits));writeFileSync(join(counts,"refused-full"),"1".repeat(5));
  const groups=()=>JSON.stringify([readRemoteCacheClientGroupsV1(root),readRemoteCacheRefusalReasonsV1(root)]),before=groups(),folder=join(counts,P.foldDirectory,"cas-hits");
  foldRemoteCacheClientCountsV1(root,()=>at);expect(groups()).toBe(before);
  at+=P.foldSettledMilliseconds;foldRemoteCacheClientCountsV1(root,()=>at);expect(readdirSync(folder)).toHaveLength(2);foldRemoteCacheClientCountsV1(root,()=>at+1);expect(readdirSync(folder),"not twice within the interval").toHaveLength(2);
  at+=P.foldIntervalMilliseconds;foldRemoteCacheClientCountsV1(root,()=>at);
  expect(readdirSync(folder)).toEqual(["base-1.json"]);expect(groups()).toBe(before);expect(readRemoteCacheClientGroupsV1(root).cas!.hits).toBe(hits);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("many answers reach the disk in one append per event, none is lost, and a process that ends at once leaves its counts too",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"client-counts-")),file=(event:string)=>join(remoteCacheClientDirectoryV1(root),event);
 try{
  mkdirSync(join(root,".git"),{recursive:true});
  for(let index=0;index<1000;index++)countRemoteCacheClientV1(root,"http://c.example:6094/cas/D","GET",200);
  countRemoteCacheClientV1(root,"http://c.example:6094/ac/D","GET",404,undefined,{miss:"new"});
  expect(existsSync(file("cas-hits"))).toBe(false);
  flushEventCountsV1();
  expect([statSync(file("cas-hits")).size,statSync(file("ac-misses")).size,statSync(file("ac-miss-new")).size]).toEqual([1000,1,1]);
  const child=Bun.spawnSync([process.execPath,"-e",`const {countRemoteCacheClientV1}=await import(${JSON.stringify(join(import.meta.dir,"..","🟦️.ts"))});for(let index=0;index<500;index++)countRemoteCacheClientV1(${JSON.stringify(root)},"http://c.example:6094/cas/D","GET",200);process.exit(0);`],{stdout:"pipe",stderr:"pipe"});
  expect(child.exitCode).toBe(0);
  expect(readFileSync(file("cas-hits"),"utf8")).toBe("1".repeat(1500));
  expect(readRemoteCacheClientGroupsV1(root).cas!.hits).toBe(1500);
 }finally{rmSync(root,{recursive:true,force:true});}
});
