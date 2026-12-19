import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import Ajv from "ajv";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {WATCH_POLICY_V1,backlogLinesV1,backlogReportV1,toolOutputFindingsV1,toolOutputLinesV1} from "../../../../../../../🔨️modules/📁️filesystem/👁️watch-policy/🟦️.ts";
import {appendEventsV1,type FleetEventV1} from "../../../📒️journal/🟦️.ts";
import {writeAttestationV1,type FleetAttestationV1} from "../../../🩺️attest/🟦️.ts";
import {readBacklogFactsV1,readBacklogV1,readTicketActivityV1} from "../🟦️.ts";
import {readTopologyV1} from "../../../🗺️topology/🟦️.ts";
import holders from "./🧫️fixtures/🫀️holders.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};
import fleetSchema from "../../../../📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json" with {type:"json"};
import {readFleetBacklogV1} from "../../../../📚️library/🏗️build/🚢️fleet-status/📥️readers/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/T",hash="a".repeat(64);
const put=(origin:string,ms:number,sequence:number,path:string,bytes:number):FleetEventV1=>({version:1,hlc:`${String(ms).padStart(13,"0")}-${String(sequence).padStart(6,"0")}-${origin}`,operation:"put",path,sha256:hash,bytes,executable:false,base:null});
const idle={passes:0,lastMs:null,dutyPercent:null},silent={publishMs:{p50:null,p95:null},applyMs:{p50:null,p95:null},samples:{publish:0,apply:0},tiers:{hot:idle,sweep:idle,file:idle,walk:idle,view:idle}};
const attestation=(originId:string,cursors:FleetAttestationV1["cursors"]):FleetAttestationV1=>({version:1,originId,groupId:"g1",platform:"linux",wallMs:Date.now(),hlc:"0000000000001-000000-"+originId,sync:true,code:"d".repeat(64),cursors,files:0,manifest:"0".repeat(64),head:null,indexTree:null,view:null,guards:null,latency:silent,queue:{incoming:0}});

test("an origin further behind than the bound is named with the busiest source of the events it still has to read",async()=>{
 const store=mkdtempSync(join(tmpdir(),"backlog-"));scratch.push(store);
 const events=Array.from({length:WATCH_POLICY_V1.backlog.maximumBehindEvents+100},(_,index)=>put("s",1_700_000_000_000,index,`.git/objects/aa/${index}`,10));
 await appendEventsV1(store,"s",events);
 await writeAttestationV1(store,attestation("w",{}));
 await writeAttestationV1(store,attestation("caught-up",{s:{segment:0,bytes:Number.MAX_SAFE_INTEGER}}));
 const read=await readBacklogV1(store),report=backlogReportV1(read.behind,read.tail);
 expect(read.behind.map(row=>row.origin)).toEqual(["w","caught-up"]);
 expect(report.over).toEqual([{origin:"w",events:events.length,bound:WATCH_POLICY_V1.backlog.maximumBehindEvents}]);
 expect(report.top[0]).toEqual({source:"vcs",events:events.length,share:100});
 expect(backlogLinesV1(report,"both")[0]).toContain("w is");
});

test("events with the entry kind and the reassertion are read as events, not as a corrupt segment",async()=>{
 const store=mkdtempSync(join(tmpdir(),"backlog-"));scratch.push(store);
 const events=Array.from({length:WATCH_POLICY_V1.backlog.maximumBehindEvents+100},(_,index):FleetEventV1=>{
  const base=put("s",1_700_000_000_000,index,`.git/objects/aa/${index}`,10);
  return index%3===0?{...base,kind:"file"}:index%3===1?{...base,kind:"file",reassert:true}:{version:1,hlc:base.hlc,operation:"delete",path:base.path,base:hash,kind:"file",executable:false};
 });
 await appendEventsV1(store,"s",events);
 await writeAttestationV1(store,attestation("w",{}));
 const read=await readBacklogV1(store),report=backlogReportV1(read.behind,read.tail);
 expect(report.over).toEqual([{origin:"w",events:events.length,bound:WATCH_POLICY_V1.backlog.maximumBehindEvents}]);
 expect(report.top[0]).toEqual({source:"vcs",events:events.length,share:100});
});
test("no origin over the bound reads no journal tail",async()=>{
 const store=mkdtempSync(join(tmpdir(),"backlog-"));scratch.push(store);
 await appendEventsV1(store,"s",[put("s",1_700_000_000_000,1,"a.ts",1)]);
 await writeAttestationV1(store,attestation("w",{}));
 expect((await readBacklogV1(store)).tail).toEqual([]);
});

test("a segment the compaction removed contributes no tail and does not fail the read",async()=>{
 const store=mkdtempSync(join(tmpdir(),"backlog-"));scratch.push(store);
 const events=Array.from({length:WATCH_POLICY_V1.backlog.maximumBehindEvents+100},(_,index)=>put("s",1_700_000_000_000,index,`.git/objects/aa/${index}`,10));
 await appendEventsV1(store,"s",events);
 await appendEventsV1(store,"t",[put("t",1_700_000_000_000,1,"a.ts",1)]);
 await writeAttestationV1(store,attestation("w",{}));
 rmSync(join(store,"v1","origins","s","segments","000000000000.jsonl"));
 const read=await readBacklogV1(store);
 expect(read.behind.map(row=>row.origin)).toEqual(["w"]);
 expect(read.tail).toEqual(["a.ts"]);
});

test("the bounded backlog sample does not decode an event after the requested prefix",async()=>{
 const store=mkdtempSync(join(tmpdir(),"backlog-"));scratch.push(store);
 await appendEventsV1(store,"s",vectors.tail.paths.map((path,index)=>put("s",vectors.nowMs,index,path,1)));
 await writeAttestationV1(store,attestation("w",{}));
 const segment=join(store,"v1","origins","s","segments","000000000000.jsonl");
 const bytes=readFileSync(segment,"utf8"),lines=bytes.split("\n");
 lines[vectors.tail.limit]="x"+lines[vectors.tail.limit]!.slice(1);
 writeFileSync(segment,lines.join("\n"));
 const read=await readBacklogV1(store,undefined,{...WATCH_POLICY_V1,backlog:{...WATCH_POLICY_V1.backlog,maximumBehindEvents:0,tailEvents:vectors.tail.limit}});
 expect(read.tail).toEqual(vectors.tail.paths.slice(0,vectors.tail.limit));
});

test.skipIf(!process.env.SEMIO_TEST_FLEET_READER)("bounded native ticket observations match the TypeScript policy and retain published progress on cancel",async()=>{
 const output=process.env.SEMIO_TEST_BACKLOG_STORE_OUT,executable=process.env.SEMIO_TEST_FLEET_READER!;
 const store=output??mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"native-backlog-"));
 if(output!==undefined)mkdirSync(store);else scratch.push(store);
 for(const origin of new Set(vectors.activity.map(row=>row.origin))){
  const rows=vectors.activity.filter(row=>row.origin===origin).sort((a,b)=>a.offset-b.offset);
  await appendEventsV1(store,origin,rows.map((event,index)=>put(origin,vectors.nowMs+event.offset,index,`${ticket}/${event.path}`,event.bytes)));
  const segments=join(store,"v1","origins",origin,"segments");
  for(const name of readdirSync(segments))utimesSync(join(segments,name),vectors.nowMs/1000,vectors.nowMs/1000);
 }
 const context={root:store,environment:{SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_NATIVE_READER:executable},language:"en" as const,now:()=>vectors.nowMs};
 const original=await readBacklogFactsV1(store,vectors.nowMs);
 expect(original.toolOutput).toEqual(vectors.findings.map(row=>({...row,path:`${ticket}/${row.path}`})));
 const published:unknown[]=[];
 expect(await readFleetBacklogV1({...context,publish:facts=>published.push(facts)})).toEqual({backlog:original});
 expect(published.length).toBeGreaterThan(1);
 const observed=spawnSync(executable,["--read-fleet","backlog",store,String(vectors.nowMs)],{encoding:"utf8"});
 expect(observed.status,observed.stderr).toBe(0);
 const messages=observed.stdout.trim().split("\n").map(line=>JSON.parse(line));
 const validate=new Ajv({strict:false}).compile({definitions:fleetSchema.definitions,$ref:"#/definitions/NativeBacklogReading"});
 for(const message of messages)expect(validate(message),JSON.stringify(validate.errors)).toBe(true);
 expect(messages.flatMap(row=>row.events?.map((event:{path:string})=>event.path.slice(ticket.length+1))??[]).sort()).toEqual([...vectors.nativeCandidates].sort());
 const cancellation=new AbortController(),retained:unknown[]=[];
 await expect(readFleetBacklogV1({...context,signal:cancellation.signal,publish:facts=>{if(facts.backlog!==undefined){retained.push(facts);cancellation.abort();}}})).rejects.toBeDefined();
 expect(retained).toHaveLength(1);
});

test("the ticket activity counts the rewrites inside the look-back and names the tool output that belongs in the generated folder",async()=>{
 const store=mkdtempSync(join(tmpdir(),"backlog-"));scratch.push(store);
 const since=1_700_000_100_000,log=`${ticket}/run1.txt`;
 await appendEventsV1(store,"s",[put("s",since-5000,1,log,5),put("s",since+1,2,log,1000),put("s",since+2,3,log,2_000_000),put("s",since+3,4,log,3_000_000),put("s",since+4,5,"src/a.ts",3),put("s",since+5,6,`${ticket}/🗑️generated/out.txt`,9_000_000),put("s",since+6,7,`${ticket}/notes.md`,10)]);
 const steps:number[]=[],activity=await readTicketActivityV1(store,since,undefined,(done,total)=>steps.push(done/total));
 expect(steps).toEqual([1]);
 expect(activity.find(row=>row.path===log)).toEqual({path:log,bytes:3_000_000,rewrites:3});
 expect(activity.some(row=>row.path==="src/a.ts"||row.path.includes("🗑️generated"))).toBe(false);
 const findings=toolOutputFindingsV1(activity);
 expect(findings.map(row=>row.path)).toEqual([log]);
 expect(toolOutputLinesV1(findings,"en")[0]).toContain("2.9 MB");
 await expect(readTicketActivityV1(store,since,AbortSignal.abort())).rejects.toBeDefined();
});

test("the facts of both reports carry the bound, the busiest source and the tool output with its look-back, and nothing when the store is quiet",async()=>{
 const store=mkdtempSync(join(tmpdir(),"backlog-"));scratch.push(store);
 const now=1_700_000_100_000,bound=WATCH_POLICY_V1.backlog.maximumBehindEvents,log=`${ticket}/run2.log`;
 expect(await readBacklogFactsV1(store,now)).toEqual({over:[],toolOutput:[]});
 await appendEventsV1(store,"s",[...Array.from({length:bound+10},(_,index)=>put("s",now-1000,index,`${ticket}/🧰️scripts/H1/proof/${index}.ts`,10)),put("s",now-500,bound+20,log,300_000)]);
 await writeAttestationV1(store,attestation("w",{}));
 const facts=await readBacklogFactsV1(store,now);
 expect(facts.over).toEqual([{origin:"w",events:bound+11,bound,source:"ticket-proof-overlay",share:100}]);
 expect(facts.toolOutput).toEqual([{path:log,bytes:300_000,rewrites:1,hours:WATCH_POLICY_V1.toolOutput.lookbackHours}]);
 await expect(readBacklogFactsV1(store,now,AbortSignal.abort())).rejects.toBeDefined();
});

test("a machine that left the fleet (silent for longer than the stale hours of the topology, off the roster) or has synchronisation off does not press every replica with its backlog, while a fresh one does, as the shared fixture of the native reader says",async()=>{
 const store=mkdtempSync(join(tmpdir(),"backlog-"));scratch.push(store);
 const now=holders.nowMs,bound=WATCH_POLICY_V1.backlog.maximumBehindEvents,expected=holders.attestations.filter(row=>row.holds).map(row=>row.origin).sort();
 expect(holders.staleHours).toBe(readTopologyV1().replica.compaction.staleHours);
 await appendEventsV1(store,"s",Array.from({length:bound+100},(_,index)=>put("s",now-1000,index,`.git/objects/aa/${index}`,10)));
 for(const row of holders.attestations)await writeAttestationV1(store,{...attestation(row.origin,{}),wallMs:now-row.ageMs,sync:row.sync});
 mkdirSync(join(store,"v1","origins","g1-m19"),{recursive:true});
 writeFileSync(join(store,"v1","origins","g1-m19","retired.json"),JSON.stringify({version:1,originId:"g1-m19",by:"g1-m01",hlc:"0",wallMs:now,reason:"off the roster",retired:true}));
 const read=await readBacklogV1(store,undefined,WATCH_POLICY_V1,now);
 expect(read.behind.map(row=>row.origin).sort()).toEqual(expected);
 const facts=await readBacklogFactsV1(store,now);
 expect(facts.over.map(row=>row.origin).sort()).toEqual(expected);
 const oracle=spawnSync("python3",["-I","-c",`import json,sys
d=json.load(sys.stdin)
print(json.dumps(sorted(r["origin"] for r in d["attestations"] if r["ageMs"]<=d["staleHours"]*3600000 and r["sync"])))`],{input:JSON.stringify(holders),encoding:"utf8"});
 expect(JSON.parse(oracle.stdout)).toEqual(expected);
});
