import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {startRemoteCacheServerV1,type RemoteCacheServerV1} from "../../../../../../../🏗️build/🌐️remote-cache/🖥️server/🟦️.ts";
import {readCasPinsV1} from "../../../../../../../🏗️build/🗄️cas/📌️pins/🟦️.ts";
import {publishUnitV1} from "../../../../💾️store/🟦️.ts";
import {createFleetClientV1,readFleetSettingsV1} from "../../../📡️client/🟦️.ts";
import {FLEET_POLICY_V1} from "../../../🪪️identity/🟦️.ts";
import {readBuildCountersV1} from "../../../📊️counters/🟦️.ts";
import {drainUploadsV1,enqueueUploadV1,type SpoolJobV1} from "../../🟦️.ts";
import {spoolLengthV1} from "../../../📏️spool-size/🟦️.ts";
import cases from "./🔣️.json";

/** 🚫️ A cache that refuses the credential of this machine (401, 403: a retired identity) ends the spool at once: its jobs leave the spool, its pin is released, nothing is retried, one bilingual notice names the refusal, and no later unit is queued for the refused identity. */
const fleet=FLEET_POLICY_V1,base=process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir(),scratch:string[]=[],servers:RemoteCacheServerV1[]=[],proxies:{stop(force?:boolean):void}[]=[];
const directory=(label:string)=>{mkdirSync(base,{recursive:true});const path=realpathSync(mkdtempSync(join(base,"den-"+label+"-")));scratch.push(path);return path;};
afterAll(async()=>{for(const proxy of proxies)proxy.stop(true);for(const server of servers)await server.stop().catch(()=>{});for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const platform={version:1,os:"darwin",arch:"arm64",host:"h",rustc:"3".repeat(64),toolchain:"",linker:"",cpu:""} as const;

for(const row of cases)test(row.name+": the spool ends, the pin is released, the notice is bilingual and said once",async()=>{
 const server=await startRemoteCacheServerV1({directory:directory("srv"),host:"127.0.0.1",port:0,maximumBytes:2**30,maximumEntryBytes:2**28,maximumAgeDays:30,defaultInstance:"main",tokens:{write:"w-token"}});servers.push(server);
 let writes=0;
 const proxy=Bun.serve({port:0,async fetch(request){
  if(request.method==="PUT"){writes++;return new Response("denied",{status:row.status});}
  return fetch(server.url+new URL(request.url).pathname+new URL(request.url).search,{method:request.method,headers:request.headers,body:request.method==="GET"||request.method==="HEAD"?undefined:await request.arrayBuffer()});
 }});proxies.push(proxy);
 const oracle=await fetch(`http://127.0.0.1:${proxy.port}/main/cas/${"0".repeat(64)}`,{method:"PUT",body:"x"});
 expect(oracle.status,"an independent request is refused the same way").toBe(row.status);writes=0;
 const cas=directory("cas"),root=directory("cache"),out=directory("out"),workspace=directory("work");
 const environment={SEMIO_REMOTE_CACHE_ENDPOINT:`http://127.0.0.1:${proxy.port}`,SEMIO_REMOTE_CACHE_INSTANCE:"main",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_TOKEN:"w-token",SEMIO_CAS_ROOT:cas,SEMIO_UNIT_CACHE_WORKSPACE_ROOT:workspace};
 process.env.SEMIO_CAS_ROOT=cas;
 writeFileSync(join(out,"lib.rs"),"pub fn id()->u32{1}\n");
 for(let index=0;index<row.units;index++){
  writeFileSync(join(out,`libcore-${index}.rlib`),"rlib bytes "+index);writeFileSync(join(out,`core-${index}.d`),`${out}/core-${index}.d: ${out}/lib.rs\n`);
  const localKey=String(index+1).repeat(64),key=String(index+4).repeat(64);
  expect(publishUnitV1(root,{key:localKey,crate:"core",cwd:out,outDir:out,laneRoot:undefined,outputs:[join(out,`libcore-${index}.rlib`),join(out,`core-${index}.d`)],stdout:"",stderr:"",stampDirectory:undefined})).toBeDefined();
  const unit:SpoolJobV1={version:1,key,localKey,slot:"2".repeat(64),crate:"core",cwd:out,workspace:null,laneRoot:null,owner:"t:1:aa",claimed:false,offer:true,costMs:1,platform,queuedMs:Date.now()};
  expect(enqueueUploadV1(root,unit)).toBe(true);
 }
 expect(readFleetSettingsV1(root,environment)!.upload).toBe(true);
 const result=await drainUploadsV1(root,environment,{idleMilliseconds:fleet.uploader.idleMilliseconds});
 expect(result).not.toBe("busy");expect(spoolLengthV1(root),"no job is kept for another try").toBe(0);
 expect(writes,"nothing is retried: each unit is tried once, its blobs concurrently").toBeLessThanOrEqual(row.units*fleet.limits.maximumUploadConcurrency);
 expect([...await readCasPinsV1(cas,Date.now())].filter(([,holder])=>holder.startsWith("unit-spool-")),"the pin is released").toEqual([]);
 const events=readFileSync(join(root,"x","uploader.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line) as {reason?:string}).filter(event=>event.reason?.startsWith("upload-denied"));
 expect(events.length,"one notice").toBe(1);expect(events[0]!.reason).toMatch(/refused.*401\/403.*\/.*abgewiesen.*401\/403/su);
 expect(readBuildCountersV1(workspace).skipReasons["upload-denied"]).toBeGreaterThanOrEqual(1);
 expect(readFleetSettingsV1(root,environment)!.upload,"no later unit is queued for the refused identity").toBe(false);
 expect(readFleetSettingsV1(root,{...environment,SEMIO_REMOTE_CACHE_TOKEN:"other-token"})!.upload,"another identity is not affected").toBe(true);
 expect(existsSync(join(root,fleet.layout.state,fleet.layout.spool))?readdirSync(join(root,fleet.layout.state,fleet.layout.spool)).filter(name=>name.endsWith(".json")):[]).toEqual([]);
},120000);

test("read refusals and transient write failures do not disable uploads",async()=>{
 const root=directory("transient"),environment={SEMIO_REMOTE_CACHE_ENDPOINT:"http://127.0.0.1:1",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_TOKEN:"token"},settings=readFleetSettingsV1(root,environment)!;
 const client=createFleetClientV1(settings,{fetch:async(_url,init)=>new Response(null,{status:init?.method==="HEAD"?403:503})});
 expect(await client.hasResult("1".repeat(64))).toBeUndefined();
 expect(await client.storeBlob("2".repeat(64),new Uint8Array([1]))).toBe("busy");
 expect(client.state()).toBe("ok");expect(readFleetSettingsV1(root,environment)!.upload).toBe(true);
});
