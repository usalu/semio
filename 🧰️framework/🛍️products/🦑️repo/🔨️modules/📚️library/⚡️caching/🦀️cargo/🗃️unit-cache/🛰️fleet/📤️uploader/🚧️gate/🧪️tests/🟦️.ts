import {afterAll,expect,spyOn,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {publishUnitV1} from "../../../../💾️store/🟦️.ts";
import {startRemoteCacheServerV1,type RemoteCacheServerV1} from "../../../../../../../🏗️build/🌐️remote-cache/🖥️server/🟦️.ts";
import {createFleetClientV1,readFleetSettingsV1} from "../../../📡️client/🟦️.ts";
import {FLEET_POLICY_V1} from "../../../🪪️identity/🟦️.ts";
import schema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import {drainUploadsV1,enqueueUploadV1,resultOutcomeV1,type SpoolJobV1} from "../../🟦️.ts";
import {spoolLengthV1} from "../../../📏️spool-size/🟦️.ts";
import {denyGateV1,gateUntilV1,keepUploadGateV1,readGateV1,uploadDeniedV1,uploadEvidenceV1,writeGateV1,type UploadGateV1} from "../🟦️.ts";
import corpus from "./🔣️.json" with {type:"json"};

/** 🚧️ A refused upload costs the queue nothing: the gate backs off by reason up to its cap (the language-agnostic corpus, checked by the Python twin as well), a denied pass touches no queue file, the queue is bounded by an age and a size cap, and producers stop queueing while the fleet cache refuses this machine. */
const fleet=FLEET_POLICY_V1,base=process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir(),scratch:string[]=[],servers:RemoteCacheServerV1[]=[];
const directory=(label:string)=>{mkdirSync(base,{recursive:true});const path=realpathSync(mkdtempSync(join(base,"gate-"+label+"-")));scratch.push(path);return path;};
afterAll(async()=>{for(const server of servers)await server.stop().catch(()=>{});if(!process.env.SEMIO_TEST_KEEP)for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const platform={version:1,os:"darwin",arch:"arm64",host:"h",rustc:"3".repeat(64),toolchain:"",linker:"",cpu:""} as const;
const job=(index:number,overrides:Partial<SpoolJobV1>={}):SpoolJobV1=>({version:1,key:index.toString(16).padStart(16,"0")+"0".repeat(48),localKey:(index+1e6).toString(16).padStart(64,"0"),slot:"2".repeat(64),crate:"core",cwd:"/w",workspace:null,laneRoot:null,owner:"t:1:aa",claimed:false,costMs:1,platform,queuedMs:Date.now(),...overrides});
const snapshot=(spool:string)=>[statSync(spool).mtimeMs,...readdirSync(spool).sort().map(name=>{const row=statSync(join(spool,name));return `${name}:${row.size}:${row.mtimeMs}:${row.ctimeMs}`;})];

test("the gate follows the shared corpus: windows double per reason up to the cap, a refusal inside a window changes nothing, a changed signature forgets, the latest reason decides; every gate validates against the schema",()=>{
 const ajv=new Ajv({strict:false});ajv.addSchema(schema);const valid=ajv.getSchema(`${schema.$id}#/definitions/UploadGate`)!;
 for(const row of corpus.cases){
  let gate:UploadGateV1|undefined;
  for(const step of row.steps){
   gate=denyGateV1(gate,step.reason,step.now,step.signature,corpus.policy);
   expect({until:gateUntilV1(gate,step.signature),attempts:gate.reasons[step.reason]!.attempts},row.name).toEqual({until:step.until,attempts:step.attempts});
   expect(valid(gate),row.name).toBe(true);
  }
 }
});

test("a refused machine writes nothing per pass: the queue keeps every file untouched, one gate file holds the refusal and grows its window only when the previous one ended, and a changed credential is tried at once",async()=>{
 const server=await startRemoteCacheServerV1({directory:directory("srv"),host:"127.0.0.1",port:0,maximumBytes:2**30,maximumEntryBytes:2**28,maximumAgeDays:30,defaultInstance:"main",tokens:{write:"w-token"}});servers.push(server);
 const root=directory("cache"),state=join(root,fleet.layout.state),spool=join(state,fleet.layout.spool),right={SEMIO_REMOTE_CACHE_ENDPOINT:server.url,SEMIO_REMOTE_CACHE_INSTANCE:"main",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_TOKEN:"w-token",SEMIO_CAS_ROOT:directory("cas")},wrong={...right,SEMIO_REMOTE_CACHE_TOKEN:"wrong-token"};
 const denied=readFleetSettingsV1(root,wrong)!.identity;
 for(let index=0;index<60;index++)expect(enqueueUploadV1(root,job(index,{queuedMs:Date.now()-index}))).toBe(true);
 writeFileSync(join(state,fleet.layout.denied),denied);
 await new Promise(done=>setTimeout(done,30));
 const before=snapshot(spool);
 for(let pass=0;pass<3;pass++){
  expect(await drainUploadsV1(root,wrong,{idleMilliseconds:0})).toMatchObject({uploaded:0,failed:0,dropped:0,deferred:60});
  expect(snapshot(spool),"pass "+pass+" wrote no queue file, created none and removed none").toEqual(before);
 }
 const gate=readGateV1(root)!;
 expect(gate.reasons.denied!.attempts,"three passes inside one window are one refusal").toBe(1);
 expect(gate.reasons.denied!.until-Date.now()).toBeLessThanOrEqual(fleet.uploader.retryBackoffMilliseconds);
 expect(uploadDeniedV1(root,wrong,denied),"producers see the refusal").toBe(true);
 expect(uploadDeniedV1(root,right,readFleetSettingsV1(root,right)!.identity),"another credential is not refused").toBe(false);
 writeGateV1(root,{...gate,reasons:{denied:{attempts:gate.reasons.denied!.attempts,until:Date.now()-1}}});
 expect(await drainUploadsV1(root,wrong,{idleMilliseconds:0})).toMatchObject({uploaded:0,failed:0,dropped:0});
 expect(readGateV1(root)!.reasons.denied!.attempts,"the next window doubles").toBe(2);
 expect(gateUntilV1(readGateV1(root),"another signature")).toBe(0);
 expect(snapshot(spool),"still no queue write").toEqual(before);
},120000);

test("a refused queue stays bounded: jobs older than the denied age go through the expiry path, and a queue above the denied cap sheds its offers first and then its oldest jobs",async()=>{
 const root=directory("bound"),state=join(root,fleet.layout.state),spool=join(state,fleet.layout.spool),environment={SEMIO_REMOTE_CACHE_ENDPOINT:"http://127.0.0.1:9",SEMIO_REMOTE_CACHE_INSTANCE:"main",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_TOKEN:"t",SEMIO_CAS_ROOT:directory("cas-bound")};
 const identity=readFleetSettingsV1(root,environment)!.identity,policy=fleet.uploader,now=Date.now();
 const old=policy.deniedJobAgeMilliseconds+60000;expect(old).toBeLessThan(policy.maximumJobAgeMilliseconds);
 for(let index=0;index<3;index++)expect(enqueueUploadV1(root,job(index,{queuedMs:now-old-index}),1e6)).toBe(true);
 const total=policy.deniedMaximumEntries+10;
 for(let index=3;index<total-10+3;index++)expect(enqueueUploadV1(root,job(index,{queuedMs:now-10000+index}),1e6)).toBe(true);
 for(let index=0;index<10;index++)expect(enqueueUploadV1(root,job(5000+index,{offer:true,queuedMs:now}),1e6)).toBe(true);
 const pending=spoolLengthV1(root);expect(pending).toBe(total+3);
 mkdirSync(state,{recursive:true});writeFileSync(join(state,fleet.layout.denied),identity);
 expect(await drainUploadsV1(root,environment,{idleMilliseconds:0})).toMatchObject({uploaded:0,failed:0});
 const names=readdirSync(spool).filter(name=>name.endsWith(".json"));
 expect(names.length,"the queue is at its cap").toBe(policy.deniedMaximumEntries);
 expect(names.some(name=>name.startsWith("offer-")),"offers are shed first").toBe(false);
 expect(names.some(name=>Number(name.slice(0,15))<now-policy.deniedJobAgeMilliseconds),"expired jobs are gone").toBe(false);
 expect(readGateV1(root)?.reasons.denied?.attempts).toBe(1);
},120000);

test("an uploader persists a new denial observed during a live pass",async()=>{
 const server=await startRemoteCacheServerV1({directory:directory("live-srv"),host:"127.0.0.1",port:0,maximumBytes:2**30,maximumEntryBytes:2**28,maximumAgeDays:30,defaultInstance:"main",tokens:{write:"w-token"}});servers.push(server);
 const root=directory("live-cache"),environment={SEMIO_REMOTE_CACHE_ENDPOINT:server.url,SEMIO_REMOTE_CACHE_INSTANCE:"main",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_TOKEN:"wrong-token",SEMIO_CAS_ROOT:directory("live-cas")};
 for(let index=0;index<10;index++)expect(enqueueUploadV1(root,job(index,{offer:true}))).toBe(true);
 await drainUploadsV1(root,environment,{idleMilliseconds:0});
 expect(uploadDeniedV1(root,environment,readFleetSettingsV1(root,environment)!.identity)).toBe(true);
 expect(readGateV1(root)?.reasons.denied?.attempts).toBe(1);
},120000);

test("a forbidden upload marks the credential denied",async()=>{
 const root=directory("forbidden"),environment={SEMIO_REMOTE_CACHE_ENDPOINT:"http://127.0.0.1:9",SEMIO_REMOTE_CACHE_ACCESS:"read-write"};
 const client=createFleetClientV1(readFleetSettingsV1(root,environment)!,{fetch:async()=>new Response(null,{status:403})});
 await client.storeBlob("1".repeat(64),new Uint8Array([1]));
 expect(client.state()).toBe("denied");
});


test("the schema's settings are the ones the corpus is computed with, and the independent Python model agrees with every case",()=>{
 const {outdatedRun,retryBackoffMilliseconds,maximumBackoffMilliseconds,deniedMaximumBackoffMilliseconds}=fleet.uploader;
 expect({retryBackoffMilliseconds,maximumBackoffMilliseconds,deniedMaximumBackoffMilliseconds,outdatedRun}).toEqual(corpus.policy);
 const twin=Bun.spawnSync([Bun.which("python3")??Bun.which("python")!,"-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))]);
 expect(twin.stdout.toString().trim()).toBe("ok");
});

test("every answer of the server to a write says about the machine what the corpus says",async()=>{
 for(const row of corpus.answers){
  const root=directory("answer"),settings=readFleetSettingsV1(root,{SEMIO_REMOTE_CACHE_ENDPOINT:"http://127.0.0.1:9",SEMIO_REMOTE_CACHE_ACCESS:"read-write"})!;
  const client=createFleetClientV1(settings,{fetch:async()=>new Response("answer",{status:row.status})});
  const verdict=row.request==="blob"?await client.storeBlob("1".repeat(64),new Uint8Array([1])):await client.storeResult("1".repeat(64),new Uint8Array([1]),"2".repeat(64));
  expect({verdict,evidence:uploadEvidenceV1(resultOutcomeV1(verdict),client.state()==="denied")??null},row.request+" "+row.status).toEqual({verdict:row.verdict as typeof verdict,evidence:row.evidence as "denied"|null});
 }
});

test("a run of outdated results closes the gate where the corpus says",()=>{
 const statusVerdict=new Map(corpus.answers.filter(row=>row.request==="result").map(row=>[row.status,row]));
 for(const row of corpus.runs){
  const root=directory("run"),gate=keepUploadGateV1({root,environment:{},identity:"a",now:()=>0,count:()=>{}});
  let index=0,closedAt:number|null=null;
  for(const [status,times] of row.results)for(let time=0;time<times!&&closedAt===null;time++){
   index++;const evidence=statusVerdict.get(status!)!.evidence;
   if(evidence==="accepted")gate.accept();else if(evidence==="outdated")gate.outdated();
   if(gate.look().phase!=="open")closedAt=index;
  }
  expect(closedAt,row.name).toBe(row.closesAt);
 }
});

/** 🧫️ A small cache on 127.0.0.1 that counts what reaches it: `answer` refuses a request with a status, else blobs and results are kept in memory. */
function countingCache(answer:(request:Request,path:string)=>number|undefined){
 const requests:string[]=[],kept=new Set<string>();
 const server=Bun.serve({hostname:"127.0.0.1",port:0,async fetch(request){
  const path=new URL(request.url).pathname;requests.push(request.method+" "+path);await request.arrayBuffer();
  const refusal=answer(request,path);if(refusal!==undefined)return new Response(request.method==="HEAD"?null:"refused",{status:refusal});
  if(request.method==="PUT"){kept.add(path);return new Response("Stored");}
  return new Response(null,{status:kept.has(path)?200:404});
 }});
 return{url:`http://127.0.0.1:${server.port}`,requests,kept,stop:()=>server.stop(true)};
}

/** 🗄️ A cache root with `units` compiled units waiting in its spool, each with its entry and objects. */
function waiting(units:number,url:string,token:string){
 const cas=directory("cas"),root=directory("cache"),out=directory("out"),environment={SEMIO_REMOTE_CACHE_ENDPOINT:url,SEMIO_REMOTE_CACHE_INSTANCE:"main",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_TOKEN:token,SEMIO_CAS_ROOT:cas},keys:string[]=[];
 process.env.SEMIO_CAS_ROOT=cas;writeFileSync(join(out,"lib.rs"),"pub fn id()->u32{1}\n");
 for(let index=0;index<units;index++){
  writeFileSync(join(out,`libcore-${index}.rlib`),"rlib bytes "+index);writeFileSync(join(out,`core-${index}.d`),`${out}/core-${index}.d: ${out}/lib.rs\n`);
  const next=job(index+1,{cwd:out,queuedMs:Date.now()-units+index});keys.push(next.key);
  expect(publishUnitV1(root,{key:next.localKey,crate:"core",cwd:out,outDir:out,laneRoot:undefined,outputs:[join(out,`libcore-${index}.rlib`),join(out,`core-${index}.d`)],stdout:"",stderr:"",stampDirectory:undefined})).toBeDefined();
  expect(enqueueUploadV1(root,next)).toBe(true);
 }
 return{root,environment,keys};
}

const notices=(root:string,code:string)=>readFileSync(join(root,"x","uploader.jsonl"),"utf8").trim().split("\n").map(line=>(JSON.parse(line) as {reason?:string}).reason??"").filter(reason=>reason.startsWith(code));
const gateFile=(root:string)=>join(root,fleet.layout.state,fleet.layout.gate);

test("a refused machine stops sending: nothing reaches the server inside a window, one probe goes out after it, a second refusal doubles the window, and success opens the gate and uploads what waited",async()=>{
 let refusing=true;const cache=countingCache(()=>refusing?401:undefined);
 try{
  const {root,environment,keys}=waiting(3,cache.url,"old-token"),first=fleet.uploader.retryBackoffMilliseconds;
  let clock=Date.now();const pass=()=>drainUploadsV1(root,environment,{idleMilliseconds:0,now:()=>clock});
  expect(await pass()).toMatchObject({uploaded:0,failed:0,dropped:0,deferred:3});
  expect(readGateV1(root)!.reasons.denied).toEqual({attempts:1,until:clock+first});
  const sent=cache.requests.length;expect(sent).toBeGreaterThan(0);
  for(let again=0;again<3;again++)await pass();
  clock+=first-1;await pass();
  expect(cache.requests.length,"nothing is sent inside the window").toBe(sent);
  clock+=1;await pass();
  expect(cache.requests.length-sent,"one probe").toBe(1);
  expect(cache.requests.at(-1)).toStartWith("PUT /main/cas/");
  expect(readGateV1(root)!.reasons.denied).toEqual({attempts:2,until:clock+2*first});
  refusing=false;await pass();
  expect(cache.requests.length,"the repair is seen at the next probe").toBe(sent+1);
  clock+=2*first;
  expect(await pass()).toMatchObject({uploaded:3,failed:0,dropped:0});
  expect(spoolLengthV1(root)).toBe(0);expect(existsSync(gateFile(root)),"the gate file is removed").toBe(false);
  for(const key of keys)expect(cache.kept.has("/main/ac/"+key)).toBe(true);
  expect(notices(root,"upload-denied").length).toBe(1);expect(notices(root,"upload-resumed").length).toBe(1);
  for(const line of [...notices(root,"upload-denied"),...notices(root,"upload-resumed")])expect(line).toContain(" / upload-");
 }finally{cache.stop();}
},120000);

test("a changed credential opens the gate at once",async()=>{
 const cache=countingCache(request=>request.headers.get("authorization")==="Bearer right-token"?undefined:403);
 try{
  const {root,environment}=waiting(2,cache.url,"old-token"),clock=Date.now();
  await drainUploadsV1(root,environment,{idleMilliseconds:0,now:()=>clock});
  expect(readGateV1(root)!.reasons.denied!.attempts).toBe(1);
  expect(await drainUploadsV1(root,{...environment,SEMIO_REMOTE_CACHE_TOKEN:"right-token"},{idleMilliseconds:0,now:()=>clock})).toMatchObject({uploaded:2,failed:0});
  expect(existsSync(gateFile(root))).toBe(false);
 }finally{cache.stop();}
},120000);

test("a run of outdated results pauses the machine; after the window the newest unit is the one probe",async()=>{
 let outdated=true;const cache=countingCache((request,path)=>outdated&&request.method==="PUT"&&path.startsWith("/main/ac/")?422:undefined);
 try{
  const units=40,{root,environment,keys}=waiting(units,cache.url,"token"),first=fleet.uploader.retryBackoffMilliseconds,results=()=>cache.requests.filter(row=>row.startsWith("PUT /main/ac/"));
  let clock=Date.now();const pass=()=>drainUploadsV1(root,environment,{idleMilliseconds:0,now:()=>clock});
  await pass();
  const refused=results().length;
  expect(refused).toBeGreaterThanOrEqual(fleet.uploader.outdatedRun);
  expect(refused,"at most the pool that was in flight follows").toBeLessThan(fleet.uploader.outdatedRun+fleet.limits.maximumUploadJobs);
  expect(spoolLengthV1(root),"the others wait").toBe(units-refused);
  const sent=cache.requests.length;await pass();expect(cache.requests.length).toBe(sent);
  expect(uploadDeniedV1(root,environment,readFleetSettingsV1(root,environment)!.identity,clock),"producers go on queueing").toBe(false);
  clock+=first;await pass();
  expect(results().length-refused,"one probe").toBe(1);expect(results().at(-1)).toBe("PUT /main/ac/"+keys.at(-1));
  expect(readGateV1(root)!.reasons.outdated).toEqual({attempts:2,until:clock+2*first});
  outdated=false;clock+=2*first;
  expect(await pass()).toMatchObject({failed:0});
  expect(spoolLengthV1(root)).toBe(0);expect(existsSync(gateFile(root))).toBe(false);
  expect(notices(root,"upload-paused").length).toBe(1);
 }finally{cache.stop();}
},120000);

test("a gate file that cannot be read or written is told once per process in both languages, refuses nothing, and uploading goes on",async()=>{
 const cache=countingCache(()=>undefined),said:string[]=[],spy=spyOn(process.stderr,"write").mockImplementation(((line:string)=>{said.push(line);return true;}) as typeof process.stderr.write);
 try{
  const {root,environment}=waiting(1,cache.url,"token"),identity=readFleetSettingsV1(root,environment)!.identity;
  mkdirSync(join(gateFile(root),"in-the-way"),{recursive:true});
  for(let again=0;again<2;again++){
   expect(uploadDeniedV1(root,environment,identity)).toBe(false);
   expect(writeGateV1(root,denyGateV1(undefined,"denied",0,"a"))).toBe(false);
  }
  expect(await drainUploadsV1(root,environment,{idleMilliseconds:0})).toMatchObject({uploaded:1,failed:0});
  for(const [code,german] of [["upload-gate-unreadable","nicht gelesen"],["upload-gate-unwritable","nicht geschrieben"]] as const){
   const lines=said.filter(line=>line.includes(code+":"));
   expect(lines.length,code).toBe(1);expect(lines[0]).toContain("cannot be");expect(lines[0]).toContain(german);
  }
  expect(readdirSync(join(root,fleet.layout.state)).filter(name=>name.endsWith(".tmp"))).toEqual([]);
 }finally{spy.mockRestore();cache.stop();}
},120000);
