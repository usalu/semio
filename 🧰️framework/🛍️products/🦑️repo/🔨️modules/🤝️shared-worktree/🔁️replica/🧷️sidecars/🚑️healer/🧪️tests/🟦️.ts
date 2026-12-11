import {afterEach,expect,setDefaultTimeout,test} from "bun:test";
setDefaultTimeout(60_000);
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {healAcquireLeaseV1,healAssigneesV1,healHistoryV1,healLeaseVerdictV1,healNoticeV1,healPinnedV1,healPlanV1,healPolicyV1,healReleaseLeaseV1,healRoundV1,healSchemaV1,healStorePathsV1} from "../🟨️.mjs";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const here=import.meta.dir,fixture=JSON.parse(readFileSync(join(here,"🧫️fixtures","🔣️.json"),"utf8")),scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"semio-heal-"));scratch.push(path);return path;};
const validate=(definition:string,value:unknown)=>compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},healSchemaV1).validate(value).length===0;

test("the fixture is valid against the schema and plans, lease verdicts and assignments give its expectations",()=>{
 expect(validate("Fixture",fixture)).toBe(true);
 for(const row of fixture.plan)expect(healPlanV1(row)).toEqual(row.expected);
 for(const row of fixture.lease)expect(healLeaseVerdictV1(row.lease,row.nowMs,row.self)).toBe(row.expected);
 for(const row of fixture.assign)expect(healAssigneesV1(row.target,row.healers,row.count)).toEqual(row.expected);
});

test("the python oracle plays the same fixture without a mismatch",()=>{
 const run=spawnSync("python3",["-I",join(here,"🐍️oracle","🐍️.py")],{encoding:"utf8"});
 expect(run.stdout).toBe("");
 expect(run.status).toBe(0);
});

test("every planned reason is a known notice with an English and a German text",()=>{
 for(const row of fixture.plan)for(const step of row.expected){const notice=healNoticeV1(step.reason.key,step.reason.params);expect(notice.en).not.toMatch(/\{[a-z]+\}/u);expect(notice.de).not.toMatch(/\{[a-z]+\}/u);}
});

test("of many healers racing for one lease exactly one holds it, and only the holder releases it",async()=>{
 const store=temporary(),now=Date.now();
 const results=await Promise.all(Array.from({length:8},(_,index)=>healAcquireLeaseV1(store,"g1-m02",`g1-h${index}`,"restart-replica",now,healPolicyV1,150)));
 const won=results.filter(row=>row.ok);
 expect(won.length).toBe(1);
 const holder=JSON.parse(readFileSync(healStorePathsV1(store).lease("g1-m02"),"utf8"));
 expect(results.filter(row=>!row.ok).every(row=>row.holder===holder.holder)).toBe(true);
 healReleaseLeaseV1(store,"g1-m02","not-the-token");
 expect((await healAcquireLeaseV1(store,"g1-m02","g1-late","wake",now,healPolicyV1,10)).ok).toBe(false);
 healReleaseLeaseV1(store,"g1-m02",won[0].token);
 expect((await healAcquireLeaseV1(store,"g1-m02","g1-late","wake",now,healPolicyV1,10)).ok).toBe(true);
 expect((await healAcquireLeaseV1(store,"g1-m02","g1-other","wake",now+healPolicyV1.leaseMilliseconds+1,healPolicyV1,10)).ok).toBe(true);
});

test("the pinned snapshot is the first complete pin; a bridge pin is skipped for the newest complete snapshot",()=>{
 const store=temporary(),code=join(store,"v1","bootstrap","code"),module="🧰️framework/m";
 const seal=(digest:string,createdMs:number,complete:boolean)=>{mkdirSync(join(code,digest),{recursive:true});writeFileSync(join(code,digest,"sealed.json"),JSON.stringify({digest,createdMs,moduleRoot:module,files:complete?[{path:`${module}/🔁️replica/📜️script.ts`,sha256:"0".repeat(64)}]:[]}));};
 const [a,b,c]=["a","b","c"].map(letter=>letter.repeat(64));
 seal(a,1,true);seal(b,3,false);seal(c,2,true);
 writeFileSync(join(store,"v1","bootstrap","event-pins.json"),JSON.stringify({pins:{"1":b}}));
 expect(healPinnedV1(store)).toBe(c);
 writeFileSync(join(store,"v1","bootstrap","event-pins.json"),JSON.stringify({pins:{"1":a}}));
 expect(healPinnedV1(store)).toBe(a);
});

const entry=(originId:string)=>({version:1,originId,platform:"macos",user:"u",port:22977,addresses:["10.0.0.9"],macs:["aa:bb:cc:dd:ee:09"],userKeys:[],hostKeys:[],sequence:1,wallMs:Date.now()});

test("a round resumes a paused agent and restarts a silent replica through the mesh, audits before and after, and respects the cool-down next round",async()=>{
 const store=temporary(),directory=temporary(),now=Date.now(),origin=(name:string)=>join(store,"v1","origins",name);
 mkdirSync(origin("g1-m02"),{recursive:true});mkdirSync(origin("g1-m03"),{recursive:true});
 writeFileSync(join(origin("g1-m02"),"attest.json"),JSON.stringify({wallMs:now-10_000,daemonDigest:""}));
 writeFileSync(join(origin("g1-m03"),"attest.json"),JSON.stringify({wallMs:now-3_600_000,daemonDigest:""}));
 const calls:string[]=[];
 const status=(stopped:object[])=>({status:0,answer:{ok:true,result:{version:1,platform:"macos",wallMs:now,uptimeSeconds:1,load:1,diskFreeBytes:200*1073741824,bootVersion:14,replicaPid:1,stopped,zombies:[]}}});
 const call=async(input:{peer:{originId:string};verb:string;args:string[]})=>{calls.push(`${input.peer.originId} ${input.verb} ${input.args.join(" ")}`.trim());if(input.verb==="status")return input.peer.originId==="g1-m02"?status([{pid:4242,ppid:1,comm:"claude",stoppedForMs:120_000},{pid:4343,ppid:1,comm:"Safari",stoppedForMs:120_000}]):status([]);return {status:0,answer:{ok:true,result:{verb:input.verb}}};};
 const round=()=>healRoundV1({storeRoot:store,self:"g1-server",directory,roster:[entry("g1-server"),entry("g1-m02"),entry("g1-m03")],revocations:{version:1,entries:[]},pinned:null,call,settleMs:10,nowMs:now});
 const first=await round();
 expect(calls).toEqual(["g1-m02 status","g1-m03 status","g1-m02 resume 4242","g1-m03 restart-replica"]);
 expect(first.rows.map(row=>`${row.peer} ${row.action} ${row.outcome}`)).toEqual(["g1-m02 resume-agents started","g1-m02 resume-agents done","g1-m03 restart-replica started","g1-m03 restart-replica done"]);
 expect(first.rows[0].notice.de.length).toBeGreaterThan(0);
 const local=readFileSync(join(directory,"heal.jsonl"),"utf8"),shared=readFileSync(healStorePathsV1(store).audit("g1-server"),"utf8");
 expect(local).toBe(shared);
 for(const row of local.trimEnd().split("\n"))expect(validate("AuditRow",JSON.parse(row))).toBe(true);
 expect(healHistoryV1(directory,now).hourCount).toBe(2);
 calls.length=0;
 const second=await round();
 expect(calls).toEqual(["g1-m02 status","g1-m03 status"]);
 expect(second.rows).toEqual([]);
});

test("a failing mesh call is audited as failed, a held lease as held, and the lease is released after an action",async()=>{
 const store=temporary(),directory=temporary(),now=Date.now(),origin=join(store,"v1","origins","g1-m05");
 mkdirSync(origin,{recursive:true});writeFileSync(join(origin,"attest.json"),JSON.stringify({wallMs:now-7_200_000,daemonDigest:""}));
 const roster=[entry("g1-server"),entry("g1-m05")],revocations={version:1,entries:[]};
 const failing=async(input:{verb:string})=>input.verb==="status"?{status:0,answer:{ok:true,result:{version:1,platform:"linux",wallMs:now,uptimeSeconds:1,load:0,diskFreeBytes:null,bootVersion:null,replicaPid:null,stopped:[],zombies:[]}}}:{status:1,answer:{ok:false,notice:{en:"no replica daemon pid",de:"keine PID"}}};
 const failed=await healRoundV1({storeRoot:store,self:"g1-server",directory,roster,revocations,pinned:null,call:failing,settleMs:10,nowMs:now});
 expect(failed.rows.map(row=>row.outcome)).toEqual(["started","failed"]);
 expect(failed.rows[1].notice.en).toContain("no replica daemon pid");
 await healAcquireLeaseV1(store,"g1-m05","g1-m01","restart-replica",now,healPolicyV1,10);
 const held=await healRoundV1({storeRoot:store,self:"g1-server",directory:temporary(),roster,revocations,pinned:null,call:failing,settleMs:10,nowMs:now});
 expect(held.rows.map(row=>`${row.outcome} ${row.notice.en.includes("g1-m01")}`)).toEqual(["held true"]);
});

test("an unreachable peer with a stale attestation is woken, a fresh one is left alone",async()=>{
 const store=temporary(),now=Date.now(),write=(name:string,ageMs:number)=>{mkdirSync(join(store,"v1","origins",name),{recursive:true});writeFileSync(join(store,"v1","origins",name,"attest.json"),JSON.stringify({wallMs:now-ageMs,daemonDigest:""}));};
 write("g1-m06",3_600_000);write("g1-m07",60_000);
 const round=await healRoundV1({storeRoot:store,self:"g1-server",directory:temporary(),roster:[entry("g1-server"),entry("g1-m06"),entry("g1-m07")],revocations:{version:1,entries:[]},pinned:null,call:async()=>({status:255,answer:undefined,error:"timeout"}),settleMs:10,nowMs:now});
 expect(round.rows.map(row=>`${row.peer} ${row.action} ${row.outcome}`)).toEqual(["g1-m06 wake started","g1-m06 wake done"]);
 expect(round.targets.map(row=>row.reachable)).toEqual([false,false]);
});
