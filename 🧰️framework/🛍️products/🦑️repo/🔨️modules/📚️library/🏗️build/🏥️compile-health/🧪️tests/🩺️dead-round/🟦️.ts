/** 🩺️ Contract: the compile health round binds every job to its held snapshot (the whole environment of a snapshot run, not the marker alone), names the crates of each job in its notices, shows a round in which every job failed without a compiler message as dead and says so in the fleet status; and the command settles the fleet store gate before it reads the machine, so a checkout with a reachable store is never answered "no fleet store". */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "../🧱️blame/🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {healthFormatV1,healthSectionV1,type HealthLandingV1,type HealthRecordV1} from "../../🟦️.ts";
import {healthNamesV1,healthRoundV1,healthWatchV1,type HealthRunRequestV1} from "../../🏃️round/🟦️.ts";
import {healthMachineV1,runHealthCliV1} from "../../⌨️command/🟦️.ts";
import {healthTextV1} from "../../📖️texts/🟦️.ts";
import {rustGraphOfIndexV1} from "../../../🦀️rust-change/🟦️.ts";
import {journalMachineV1} from "../../../📜️change-journal/🟦️.ts";

const crates=fixture.crates,landings=fixture.landings as readonly HealthLandingV1[];
const graph=rustGraphOfIndexV1({byDirectory:new Map(crates.map(row=>[row.dir,row.name] as const)),dependencies:new Map(crates.map(row=>[row.name,row.needs] as const)),workspaces:new Map(crates.map(row=>[row.name,row.workspace] as const))});
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-dead-round-")));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const binding={SEMIO_SOURCE_SNAPSHOT:"sha256:"+"c".repeat(64),SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:"/live",SEMIO_SOURCE_SNAPSHOT_RECEIPT:"/snap.receipt.json",SEMIO_WORKSPACE_ROOT:"/snap",REPO_ROOT:"/snap",SEMIO_MACHINE_STATE_DIRECTORY:"/live/.cache"};
const crash="Internal error: Bounded physical current reset intent required: partition leases entry /snap/.cache/b/l/image.json is link nlink 1";
const world=(store:HealthRecordV1[],ran:HealthRunRequestV1[],notices:string[],stderr:string)=>({
 now:()=>1_000_000,landings:()=>landings.slice(0,3),records:()=>[...store],publish:(_s:string,record:HealthRecordV1)=>{store[0]=record;},
 graph:()=>graph,source:()=>(crate:string)=>crates.find(row=>row.name===crate)!.source,self:{origin:"g1-m01",load:0,cores:8,freeMegabytes:16384},peers:()=>[],languages:["en"] as const,environment:{},
 busy:async()=>false,sleep:async()=>{},tickets:async()=>[],notice:(line:string)=>notices.push(line),snapshot:async()=>({root:"/snap",digest:binding.SEMIO_SOURCE_SNAPSHOT,environment:binding}),
 run:async(request:HealthRunRequestV1)=>{ran.push(request);return {code:1,stdout:"",stderr};},
});

test("the names of a job are the first three crates and the count of the rest",()=>{
 expect(healthNamesV1(["a","b"])).toBe("a, b");
 expect(healthNamesV1(["a","b","c","d","e"])).toBe("a, b, c +2");
});

test("every job runs bound to the held snapshot with the live root, receipt, workspace roots and machine state, and a round where every job failed is dead and names the cause and the crates in both languages",scratch(async()=>{
 const store:HealthRecordV1[]=[],ran:HealthRunRequestV1[]=[],notices:string[]=[];
 const result=await healthRoundV1({root:"/live",origin:"g1-m01",store:"s"},world(store,ran,notices,crash),policy as never);
 expect(result.ran).toBe(4);
 for(const request of ran){expect(request.cwd).toBe("/snap");expect(request.environment).toMatchObject({SEMIO_AGENT:"compile-health",...binding,SEMIO_REPO_SELF_REINSTALL:"off"});}
 expect(store[0]!.jobs.map(job=>job.state)).toEqual(["failed","failed","failed","failed"]);
 const starts=notices.filter(line=>line.includes("crates:"));
 expect(starts.length).toBe(4);expect(starts.every(line=>/crates: [a-z]/u.test(line))).toBe(true);
 const dead=notices.find(line=>line.includes("DEAD ROUND"));
 expect(dead).toContain("all 4 of 4 jobs failed");expect(dead).toContain("Bounded physical current reset intent required");
 const german:string[]=[];
 await healthRoundV1({root:"/live",origin:"g1-m01",store:"s"},{...world([],[],german,crash),languages:["de"]},policy as never);
 expect(german.some(line=>line.includes("TOTER DURCHLAUF")&&line.includes("alle 4 von 4"))).toBe(true);
 const section=healthSectionV1(store,1_000_000)!;
 expect(section.jobs).toMatchObject({done:0,failed:4});
 const line=healthFormatV1(section,"en").find(row=>row.includes("failed without a compiler message"));
 expect(line).toContain("4 of 4 jobs failed");expect(line).toContain("0 are done");
 expect(healthFormatV1(section,"de").some(row=>row.includes("scheiterten ohne Compiler-Meldung"))).toBe(true);
}));

test("a watch round that throws is reported with every placeholder of the notice filled and the loop goes on",scratch(async()=>{
 const notices:string[]=[],control=new AbortController();let rounds=0;
 await healthWatchV1({root:"/live",origin:"g1-m01",store:"s"},{...world([],[],notices,crash),signal:control.signal,snapshot:async()=>{rounds++;if(rounds>=2)control.abort();throw Error("snapshot refused");}},policy as never);
 expect(rounds).toBe(2);
 expect(notices.filter(line=>line.includes("snapshot refused")).length).toBe(2);
}));

test("a round where some jobs finished reports the faults without calling the round dead",scratch(async()=>{
 const store:HealthRecordV1[]=[],notices:string[]=[];let count=0;
 await healthRoundV1({root:"/live",origin:"g1-m01",store:"s"},{...world(store,[],notices,crash),run:async()=>{count++;return count===1?{code:1,stdout:"",stderr:crash}:{code:0,stdout:"",stderr:""};}},policy as never);
 expect(notices.some(line=>line.includes("DEAD ROUND"))).toBe(false);
 expect(notices.some(line=>line.includes("1 of 4 jobs failed without a compiler message"))).toBe(true);
}));

const checkout=(directory:string,store:string)=>{mkdirSync(join(directory,".cache","f"),{recursive:true});mkdirSync(store,{recursive:true});writeFileSync(join(directory,".cache","f","machine.json"),JSON.stringify({originId:"g1-m01",storeRoot:store}));};

test("the store gate is settled before the machine is read: a checkout with a reachable fleet store answers its machine (it used to answer no fleet store), a checkout without a machine record answers none",scratch(async directory=>{
 const store=join(directory,"store");checkout(directory,store);
 expect(journalMachineV1(directory,{})).toBeUndefined();
 const notices:string[]=[];
 expect(await healthMachineV1(directory,{},line=>notices.push(line),["en"])).toEqual({origin:"g1-m01",store});
 expect(notices).toEqual([]);
 const empty=join(directory,"empty");mkdirSync(empty);
 expect(await healthMachineV1(empty,{},()=>{},["en"])).toBeUndefined();
}));

test("the command with a reachable fleet store runs and with no machine record refuses with the no fleet store text",scratch(async directory=>{
 const store=join(directory,"store");checkout(directory,store);
 const lines:string[]=[],control=new AbortController();control.abort();
 expect(await runHealthCliV1(directory,["schedule","--watch"],{SEMIO_LANGUAGE:"en"},line=>lines.push(line),{signal:control.signal})).toBe(0);
 expect(lines.some(line=>line===healthTextV1("en","machine.missing"))).toBe(false);
 const empty=join(directory,"empty");mkdirSync(empty);const refused:string[]=[];
 expect(await runHealthCliV1(empty,["schedule","--watch"],{SEMIO_LANGUAGE:"en"},line=>refused.push(line),{signal:control.signal})).toBe(1);
 expect(refused).toContain(healthTextV1("en","machine.missing"));
}));

test("a job that fails with the same fault again and again is paused, then blocked and skipped by the round, and a changed source clears it",scratch(async()=>{
 const store:HealthRecordV1[]=[],ran:HealthRunRequestV1[]=[],notices:string[]=[];let at=1_000_000;
 const cause2="Cargo runs only through the native repo binary repository:command failed with exit code 1",rows=(source:string)=>({...world(store,ran,notices,cause2),now:()=>at,source:()=>(crate:string)=>crates.find(row=>row.name===crate)!.source+source});
 for(let attempt=0;attempt<3;attempt++){await healthRoundV1({root:"/live",origin:"g1-m01",store:"s"},rows(""),policy as never);at+=3_600_000;}
 expect(store[0]!.jobs.map(job=>job.state)).toEqual(["blocked","blocked","blocked","blocked"]);
 expect(notices.some(line=>line.includes("BLOCKED")),notices.join("\n")).toBe(true);
 const german:string[]=[],gstore:HealthRecordV1[]=[];let gt=1_000_000;
 for(let attempt=0;attempt<3;attempt++){await healthRoundV1({root:"/live",origin:"g1-m01",store:"s"},{...world(gstore,[],german,cause2),languages:["de"],now:()=>gt},policy as never);gt+=3_600_000;}
 expect(german.some(line=>line.includes("BLOCKIERT")),german.join("\n")).toBe(true);
 const before=ran.length;await healthRoundV1({root:"/live",origin:"g1-m01",store:"s"},rows(""),policy as never);
 expect(ran.length).toBe(before);
 expect(healthSectionV1(store,at)!.jobs).toMatchObject({done:0,failed:4});
 await healthRoundV1({root:"/live",origin:"g1-m01",store:"s"},rows("//changed"),policy as never);
 expect(ran.length).toBe(before+4);
}));
