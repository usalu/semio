import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {startRemoteCacheServerV1,type RemoteCacheServerV1} from "../../../../../../../🏗️build/🌐️remote-cache/🖥️server/🟦️.ts";
import {createFleetClientV1,readFleetSettingsV1} from "../../../📡️client/🟦️.ts";
import {FLEET_POLICY_V1} from "../../../🪪️identity/🟦️.ts";
import schema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import {drainUploadsV1,enqueueUploadV1,type SpoolJobV1} from "../../🟦️.ts";
import {spoolLengthV1} from "../../../📏️spool-size/🟦️.ts";
import {denyGateV1,gateUntilV1,readGateV1,uploadDeniedV1,writeGateV1,type UploadGateV1} from "../🟦️.ts";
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
 mkdirSync(state,{recursive:true});writeFileSync(join(state,fleet.layout.denied),identity);
 const old=policy.deniedJobAgeMilliseconds+60000;expect(old).toBeLessThan(policy.maximumJobAgeMilliseconds);
 for(let index=0;index<3;index++)expect(enqueueUploadV1(root,job(index,{queuedMs:now-old-index}),1e6)).toBe(true);
 const total=policy.deniedMaximumEntries+10;
 for(let index=3;index<total-10+3;index++)expect(enqueueUploadV1(root,job(index,{queuedMs:now-10000+index}),1e6)).toBe(true);
 for(let index=0;index<10;index++)expect(enqueueUploadV1(root,job(5000+index,{offer:true,queuedMs:now}),1e6)).toBe(true);
 const pending=spoolLengthV1(root);expect(pending).toBe(total+3);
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
 await client.hasResult("1".repeat(64));
 expect(client.state()).toBe("denied");
});
