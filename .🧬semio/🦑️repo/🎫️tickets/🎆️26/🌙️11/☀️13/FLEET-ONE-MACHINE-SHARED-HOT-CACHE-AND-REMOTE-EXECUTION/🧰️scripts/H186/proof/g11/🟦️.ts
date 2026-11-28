import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {WATCH_POLICY_V1,backlogLinesV1,backlogReportV1,toolOutputFindingsV1,toolOutputLinesV1} from "../g1/🟦️.ts";
import {appendEventsV1,type FleetEventV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
import {writeAttestationV1,type FleetAttestationV1} from "../g25/🟦️.ts";
import {readBacklogV1,readTicketActivityV1} from "../g10/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/T",hash="a".repeat(64);
const put=(origin:string,ms:number,sequence:number,path:string,bytes:number):FleetEventV1=>({version:1,hlc:`${String(ms).padStart(13,"0")}-${String(sequence).padStart(6,"0")}-${origin}`,operation:"put",path,sha256:hash,bytes,executable:false,base:null});
const attestation=(originId:string,cursors:FleetAttestationV1["cursors"]):FleetAttestationV1=>({version:1,originId,groupId:"g1",platform:"linux",wallMs:1,hlc:"0000000000001-000000-"+originId,sync:true,code:"d".repeat(64),cursors,files:0,manifest:"0".repeat(64),head:null,indexTree:null,view:null,guards:null,latency:{} as never,queue:{incoming:0}});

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

test("no origin over the bound reads no journal tail",async()=>{
 const store=mkdtempSync(join(tmpdir(),"backlog-"));scratch.push(store);
 await appendEventsV1(store,"s",[put("s",1_700_000_000_000,1,"a.ts",1)]);
 await writeAttestationV1(store,attestation("w",{}));
 expect((await readBacklogV1(store)).tail).toEqual([]);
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
