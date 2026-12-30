/** 🔁️ Contract: the back-off of a machine grows by rounds, not by requests. Requests that break off together open the first step, only the failed probe of an ended outage makes it longer, a late failure changes nothing and looking uses no probe; the rows equal an independent model. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import Ajv from "ajv";
import {remoteCacheFetchV1} from "../../🟦️.ts";
import {cacheRefusalPathV1,createCacheRefusalHoldsV1} from "../../🚧️refusal/🟦️.ts";
import schema from "../../🚧️refusal/🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};

const roots:string[]=[],directory=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`semio-hold-rounds-${label}-`));roots.push(path);return path;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const valid=new Ajv({strict:false}).compile(schema);
const fileOf=(root:string):{version:1;holds:Record<string,{attempts:number;sinceMs:number;untilMs:number;probeMs?:number}>}=>existsSync(cacheRefusalPathV1(root))?JSON.parse(readFileSync(cacheRefusalPathV1(root),"utf8")):{version:1,holds:{}};

test("the vectors are the output of the independent Python oracle",()=>{
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),"--check"],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
});

for(const scenario of vectors.scenarios)test(`hold rounds: ${scenario.id}`,()=>{
 const root=directory("rounds");let now=0;
 if("file" in scenario){mkdirSync(dirname(cacheRefusalPathV1(root)),{recursive:true});writeFileSync(cacheRefusalPathV1(root),JSON.stringify({version:1,holds:scenario.file}));}
 const make=()=>createCacheRefusalHoldsV1({root,policy:{...vectors.policy,observeMilliseconds:scenario.observeMilliseconds},now:()=>now}),processes={a:make(),b:make()};
 for(const [index,step] of scenario.steps.entries()){
  now=step.at;
  const holds=processes[step.who as "a"|"b"],label=`${scenario.id} step ${index} ${step.op} at ${step.at}`;
  if(step.op==="ask")expect(holds.held(step.key)===undefined?"send":"held",label).toBe((step as {answer:string}).answer);
  else if(step.op==="look"){const before=JSON.stringify(fileOf(root));expect(holds.peek(step.key)===undefined?"free":"held",label).toBe((step as {answer:string}).answer);expect(JSON.stringify(fileOf(root)),`${label} changes nothing`).toBe(before);}
  else if(step.op==="ok")holds.clear(step.key);
  else holds.refuse(step.key,step.key.startsWith("read:")?holds.stamp():"stamp",step.key.startsWith("read:")?"unknown":"unreachable",(step as {sent:number}).sent);
  const row=fileOf(root).holds[step.key];
  expect(row===undefined?null:{attempts:row.attempts,sinceMs:row.sinceMs,untilMs:row.untilMs,...row.probeMs===undefined?{}:{probeMs:row.probeMs}},label).toEqual(step.row);
  expect(valid(fileOf(root)),JSON.stringify(valid.errors)).toBe(true);
 }
});

const together=(answer:()=>Response):typeof fetch=>{
 let arrived=0,release!:()=>void;const all=new Promise<void>(done=>{release=done;});
 return (async()=>{if(++arrived===vectors.requests)release();await all;return answer();}) as unknown as typeof fetch;
};
const client=(root:string,base:typeof fetch):typeof fetch=>remoteCacheFetchV1({SEMIO_WORKSPACE_ROOT:root,SEMIO_REMOTE_CACHE_ENDPOINT:"http://10.0.0.5:6090",SEMIO_REMOTE_CACHE_TOKEN:"token-token-token-12"},{root,base});
const ask=(call:typeof fetch)=>Promise.allSettled(Array.from({length:vectors.requests},(_,index)=>call(`http://10.0.0.5:6090/semio/ac/${String(index).repeat(64)}`)));
const only=(root:string)=>{const rows=Object.values(fileOf(root).holds);expect(rows.length).toBe(1);return {attempts:rows[0]!.attempts,milliseconds:rows[0]!.untilMs-rows[0]!.sinceMs};};

test("requests of one client that break off together open the first step, not the maximum",async()=>{
 const root=directory("outage");
 const results=await ask(client(root,together(()=>{throw new TypeError("connection refused");})));
 expect(results.filter(row=>row.status==="rejected").length).toBe(vectors.requests);
 const found=only(root);expect(found.attempts).toBe(vectors.first.attempts);expect(found.milliseconds).toBeLessThan(vectors.first.milliseconds+2000);expect(found.milliseconds).toBeGreaterThanOrEqual(vectors.first.milliseconds);
});

test("requests of one client refused together for their credential open the first step, not the maximum",async()=>{
 const root=directory("credential");
 await ask(client(root,together(()=>new Response("",{status:401}))));
 const found=only(root);expect(found.attempts).toBe(vectors.first.attempts);expect(found.milliseconds).toBeLessThan(vectors.first.milliseconds+2000);
});
