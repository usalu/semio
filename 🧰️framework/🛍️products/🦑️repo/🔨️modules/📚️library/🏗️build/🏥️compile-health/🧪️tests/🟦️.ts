import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🧱️blame/🔣️.json" with {type:"json"};
import policy from "../🔣️.json" with {type:"json"};
import texts from "../📖️texts/🔣️.json" with {type:"json"};
import {healthArgumentsV1,healthBlameV1,healthCountsV1,healthFormatV1,healthLandingsFromMarkdownV1,healthMergeV1,healthPlanV1,healthReadRecordsV1,healthRevisionV1,healthSectionV1,healthShareV1,healthWriteRecordV1,readHealthPolicyV1,validateHealthDocumentV1,type HealthLandingV1,type HealthRecordV1,type HealthRowV1} from "../🟦️.ts";
import {healthRoundV1,healthYieldWatchV1,type HealthRunRequestV1} from "../🏃️round/🟦️.ts";
import {readRustPolicyV1,rustGraphOfIndexV1} from "../../🦀️rust-change/🟦️.ts";
import {runFleetCliV1} from "../../🚢️fleet-status/⌨️command/🟦️.ts";
import {readFleetHealthV1} from "../../🚢️fleet-status/📥️readers/🟦️.ts";
import {runHealthCliV1} from "../⌨️command/🟦️.ts";

const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{mkdirSync(artifacts,{recursive:true});const directory=mkdtempSync(join(artifacts,"semio-compile-health-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const run=spawnSync("python3",["-I",join(import.meta.dir,"🧱️blame","🐍️.py"),join(import.meta.dir,"🧱️blame","🔣️.json")],{encoding:"utf8"});
const oracle=JSON.parse(run.stdout) as {landings:unknown;blame:Record<string,string[]>;plan:{id:string;family:string;workspace:string;crates:string[]}[];owners:Record<string,string>};
const rust=readRustPolicyV1({...readRustPolicyV1(),gate:{...readRustPolicyV1().gate,groupCrates:fixture.groupCrates}});
const crates=fixture.crates,landings=fixture.landings as readonly HealthLandingV1[];
const graph=rustGraphOfIndexV1({byDirectory:new Map(crates.map(row=>[row.dir,row.name] as const)),dependencies:new Map(crates.map(row=>[row.name,row.needs] as const)),workspaces:new Map(crates.map(row=>[row.name,row.workspace] as const))});
const source=(crate:string):string=>crates.find(row=>row.name===crate)!.source;
const wide=(candidates:number)=>readHealthPolicyV1({...policy,limits:{...policy.limits,candidates}});

test("every text has both languages and the policy and schema accept a record and refuse an unknown property",()=>{
 for(const row of Object.values(texts.messages))expect(row.en.length>0&&row.de.length>0).toBe(true);
 expect(readHealthPolicyV1().version).toBe(1);
 expect(()=>readHealthPolicyV1({version:2})).toThrow();
 const record:HealthRecordV1={version:1,origin:"g1-m01",atMs:5,revision:{id:"L1",atMs:1,landings:1},startedAtMs:4,planned:1,jobs:[{id:"j",family:"tests",state:"done",crates:2,seconds:1,code:0,atMs:5}],covered:{j:1},counts:{ok:1,broken:1,blocked:0},rows:[{crate:"b",family:"tests",workspace:"Cargo.toml",status:"broken",firstError:{message:"x"},sinceMs:1,sinceRevision:"L1"}]};
 expect(validateHealthDocumentV1("Record",record)).toEqual([]);
 expect(validateHealthDocumentV1("Record",{...record,extra:1}).length).toBeGreaterThan(0);
 expect(validateHealthDocumentV1("Record",{...record,rows:[{...record.rows[0],status:"ok"}]}).length).toBeGreaterThan(0);
});

test("the landing entries of landings.md are read like the fixture and the oracle: lane, title, UTC time from the rollback point, paths without their marks; an entry without a rollback point is skipped",()=>{
 const got=healthLandingsFromMarkdownV1(fixture.markdown);
 expect(got).toEqual(fixture.landingsParsed as never);
 expect(got).toEqual(oracle.landings as never);
 expect(healthRevisionV1(got)).toEqual({id:"stage-two-20261201T000000-aaaaaa",atMs:1796083200000,landings:2});
 expect(healthRevisionV1([])).toEqual({id:"none",atMs:0,landings:0});
 expect(healthRevisionV1(got,1796083200000+60_000)).toEqual({id:"stage-two-20261201T000000-aaaaaa",atMs:1796083200000,landings:2});
 expect(healthRevisionV1(got,1796083200000+3*86_400_000+5*3_600_000)).toEqual({id:"tree-20261204T0000",atMs:1796083200000+3*86_400_000,landings:2});
 expect(healthRevisionV1([],1796083200000+13*3_600_000)).toEqual({id:"tree-20261201T1200",atMs:1796083200000+12*3_600_000,landings:0});
});

test("the landings that probably broke a crate equal the fixture and the oracle: nearest dependency first, then the longer path match (a complete path beats a suffix), then the newer landing; a lock file last; only the window counts",()=>{
 for(const row of fixture.blame){
  const got=healthBlameV1({crate:row.crate,graph,landings,fromMs:row.fromMs,toMs:row.toMs,windowExact:row.windowExact},wide(row.limit));
  expect([row.id,got.candidates.map(candidate=>candidate.id)]).toEqual([row.id,row.expect]);
  expect([row.id,got.candidates.map(candidate=>candidate.id)]).toEqual([row.id,oracle.blame[row.id]]);
  expect([got.fromMs,got.toMs,got.windowExact]).toEqual([row.fromMs,row.toMs,row.windowExact]);
 }
 expect(healthBlameV1({crate:"c",graph,landings,fromMs:0,toMs:10000,windowExact:false}).candidates.map(candidate=>candidate.exact)).toEqual([false,true,false]);
});

test("the plan compiles every crate with its tests and every wasm-shipped or wasm-gated crate for the wasm target, per workspace in groups, equal to the oracle; a job names its family, workspace and crates",()=>{
 const plan=healthPlanV1(graph,source,policy as never,rust);
 expect(plan).toEqual(oracle.plan as never);
 expect(plan.map(job=>job.family)).toEqual(["tests","tests","tests","wasm","wasm"]);
 expect(new Set(plan.map(job=>job.id)).size).toBe(plan.length);
 const wasm=plan.find(job=>job.family==="wasm"&&job.workspace==="Cargo.toml")!;
 expect(healthArgumentsV1(wasm,2,rust).join(" ")).toBe("cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --jobs 2 -p b");
 expect(healthArgumentsV1(plan[0]!,2,rust).join(" ")).toBe("cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 2 -p a -p b");
 expect(healthArgumentsV1(plan.find(job=>job.workspace!=="Cargo.toml")!,2,rust)).toContain("✏️s/🔌️plugins/Cargo.toml");
});

test("the jobs of a round are shared like the oracle: the idle machine with the highest weight owns a job, a finished job is gone, no peers or a late round give every job to this machine",()=>{
 const plan=oracle.plan as never as ReturnType<typeof healthPlanV1>,peers=fixture.peers.map(origin=>({origin,ready:true,idle:fixture.idle.includes(origin)}));
 const round={startedAtMs:1000,nowMs:2000},one=healthShareV1(plan,new Set(),"g1-m01",peers,round);
 expect(one.mine.map(job=>job.id)).toEqual(plan.filter(job=>oracle.owners[job.id]==="g1-m01").map(job=>job.id));
 expect(one.left.map(job=>job.id)).toEqual(plan.filter(job=>oracle.owners[job.id]!=="g1-m01").map(job=>job.id));
 expect(healthShareV1(plan,new Set(),"g1-m03",peers,round).mine).toEqual([]);
 expect(healthShareV1(plan,new Set([plan[0]!.id]),"g1-m01",[],round).mine.map(job=>job.id)).toEqual(plan.slice(1).map(job=>job.id));
 expect(healthShareV1(plan,new Set(),"g1-m03",peers,{startedAtMs:1000,nowMs:1000+policy.schedule.takeoverSeconds*1000}).mine.length).toBe(plan.length);
});

test("a job refused because the installed repo is older than the checkout's Cargo contract blocks its crates with the refusal and never breaks them",()=>{
 const job={id:"tests:Cargo.toml:y",family:"tests",workspace:"Cargo.toml",crates:["a","b"]},revision={id:"L10",atMs:10000,landings:10};
 const refusal="Repository Cargo ingress unavailable: the installed repo is older than the checkout's Cargo contract; reinstall it with `repo run repo-mcp:install`.";
 const merged=healthMergeV1({before:[],covered:{},revision,outcomes:[{job,state:"failed",seconds:1,code:1,errors:new Map(),built:new Set(),fault:refusal}],landings,graph},wide(8));
 expect(merged.rows.map(row=>[row.crate,row.status])).toEqual([["a","blocked"],["b","blocked"]]);
 expect(merged.rows[0]!.firstError!.message).toContain("Cargo ingress unavailable");
 const real=healthMergeV1({before:[],covered:{},revision,outcomes:[{job,state:"failed",seconds:1,code:1,errors:new Map(),built:new Set(),fault:"rustc crashed"}],landings,graph},wide(8));
 expect(real.rows.map(row=>[row.crate,row.status])).toEqual([["(cargo)","broken"]]);
});

test("a merge keeps the since and the blame of a crate that stays broken, gives a new break the landings after the last covered time of its job, marks a skipped crate blocked and a job that failed without a crate as one broken (cargo) row, and leaves a yielded job uncovered",()=>{
 const job={id:"tests:Cargo.toml:x",family:"tests",workspace:"Cargo.toml",crates:["a","b","c"]},revision={id:"L10",atMs:10000,landings:10};
 const outcome=(state:"done"|"yielded"|"failed",errors:[string,{message:string}][],built:string[],fault?:string)=>({job,state,seconds:1,code:state==="done"?101:-1,errors:new Map(errors),built:new Set(built),...fault===undefined?{}:{fault}});
 const first=healthMergeV1({before:[],covered:{[job.id]:3000},revision,outcomes:[outcome("done",[["b",{message:"E0425 cannot find"}]],["a"])],landings,graph},wide(8));
 expect(first.rows.map(row=>[row.crate,row.status,row.sinceRevision])).toEqual([["b","broken","L10"],["c","blocked","L10"]]);
 expect(first.rows[0]!.blame).toMatchObject({fromMs:3000,toMs:10000,windowExact:true});
 expect(first.rows[0]!.blame!.candidates.map(candidate=>candidate.id)).toEqual(["L9","L10","L7"]);
 expect(first.covered[job.id]).toBe(10000);
 const later=healthMergeV1({before:first.rows,covered:first.covered,revision:{id:"L11",atMs:11000,landings:11},outcomes:[outcome("done",[["b",{message:"still"}]],["a"])],landings:[...landings,{id:"L11",lane:"H11",title:"b again",atMs:10500,paths:["b/src/lib.rs"],exact:false}],graph},wide(8));
 expect(later.rows[0]).toMatchObject({crate:"b",sinceRevision:"L10",sinceMs:10000,firstError:{message:"still"}});
 expect(later.rows[0]!.blame).toEqual(first.rows[0]!.blame);
 const fixed=healthMergeV1({before:later.rows,covered:later.covered,revision:{id:"L12",atMs:12000,landings:12},outcomes:[outcome("done",[],["a","b","c"])],landings,graph},wide(8));
 expect(fixed.rows).toEqual([]);
 const never=healthMergeV1({before:[],covered:{},revision,outcomes:[outcome("done",[["a",{message:"x"}]],[])],landings,graph},wide(8));
 expect(never.rows[0]!.blame!.windowExact).toBe(false);expect(never.rows[0]!.blame!.fromMs).toBe(0);
 const failed=healthMergeV1({before:[],covered:{},revision,outcomes:[outcome("failed",[],[],"cargo: lock file out of date")],landings,graph},wide(8));
 expect(failed.rows).toEqual([{crate:"(cargo)",family:"tests",workspace:"Cargo.toml",status:"broken",firstError:{message:"cargo: lock file out of date"},sinceMs:10000,sinceRevision:"L10"}]);
 const yielded=healthMergeV1({before:[],covered:{},revision,outcomes:[outcome("yielded",[],[])],landings,graph},wide(8));
 expect(yielded).toEqual({rows:[],covered:{}});
 expect(healthCountsV1([{id:"j",family:"tests",state:"done",crates:3,seconds:1,code:101,atMs:1},{id:"k",family:"tests",state:"failed",crates:2,seconds:1,code:1,atMs:1}],[...first.rows,...failed.rows])).toEqual({ok:1,broken:2,blocked:1});
});

const cargo=(built:string[],errors:Record<string,string>={})=>[...built.map(name=>JSON.stringify({reason:"compiler-artifact",package_id:`path+file:///x/${name}#0.1.0`})),...Object.entries(errors).map(([name,message])=>JSON.stringify({reason:"compiler-message",package_id:`path+file:///x/${name}#0.1.0`,message:{level:"error",message,code:{code:"E0425"},spans:[{is_primary:true,file_name:`crates/${name}/src/lib.rs`,line_start:3}]}}))].join("\n")+"\n";
const ports=(store:HealthRecordV1[],clock:{now:number},options:{busy?:()=>Promise<boolean>;errors?:Record<string,string>;ran?:HealthRunRequestV1[];landings?:readonly HealthLandingV1[]}={})=>({
 now:()=>clock.now,landings:()=>options.landings??landings.slice(0,3),records:()=>[...store],publish:(_s:string,record:HealthRecordV1)=>{expect(validateHealthDocumentV1("Record",record)).toEqual([]);const at=store.findIndex(item=>item.origin===record.origin);if(at<0)store.push(record);else store[at]=record;},
 graph:()=>graph,source:()=>source,self:{origin:"g1-m01",load:0,cores:8,freeMegabytes:16384},peers:()=>[],languages:["en"] as const,environment:{},
 busy:options.busy??(async()=>false),sleep:async()=>{},tickets:async()=>[],
 run:async(request:HealthRunRequestV1)=>{options.ran?.push(request);const list=request.argv.join(" "),members=[...list.matchAll(/-p (\S+)/gu)].map(hit=>hit[1]!),errors=Object.fromEntries(Object.entries(options.errors??{}).filter(([name])=>members.includes(name)&&!list.includes("--target")));return {code:Object.keys(errors).length?101:0,stdout:cargo(members.filter(name=>!(name in errors)&&!(members.includes("b")&&Object.keys(errors).length&&name==="c")),errors),stderr:""};},
});

test("a round plans for the revision of the newest landing, runs every job of this machine at the lowest priority on the snapshot, publishes after each job, names the landings that probably broke a crate, is idle when the revision is done, limited right after the last round and starts again for a later revision keeping what is still broken",scratch(async()=>{
 const store:HealthRecordV1[]=[],clock={now:1_000_000},ran:HealthRunRequestV1[]=[],notices:string[]=[];
 const first=await healthRoundV1({root:"/live",origin:"g1-m01",store:"s"},{...ports(store,clock,{errors:{b:"cannot find value"},ran}),notice:line=>notices.push(line),snapshot:async()=>({root:"/snap",digest:"sha256:abc"})},policy as never);
 expect(first.state).toBe("ran");expect(first.ran).toBe(4);expect(first.revision.id).toBe("L3");
 expect(ran.every(request=>request.cwd==="/snap"&&request.priority===policy.schedule.priority&&request.environment.SEMIO_AGENT==="compile-health"&&request.environment.SEMIO_HOST_CAPACITY_PRIORITY==="background"&&request.environment.SEMIO_SOURCE_SNAPSHOT==="sha256:abc")).toBe(true);
 const record=store[0]!;
 expect(record.jobs.map(job=>job.state)).toEqual(["done","done","done","done"]);
 expect(record.rows.map(row=>[row.crate,row.family,row.status])).toEqual([["b","tests","broken"],["c","tests","blocked"]]);
 expect(record.rows[0]!.blame!.candidates.map(candidate=>candidate.id)).toEqual(["L2","L1"]);
 expect(record.counts).toEqual({ok:3+1+1+1-1,broken:1,blocked:1});
 expect(record.digest).toBe("sha256:abc");expect(record.planned).toBe(4);
 expect(notices.some(line=>line.startsWith("Compile health: round for revision L3, 4 jobs planned, 4 for this machine"))).toBe(true);
 const idle=await healthRoundV1({root:"/live",origin:"g1-m01",store:"s"},ports(store,clock),policy as never);
 expect(idle.state).toBe("idle");
 const more=[...landings.slice(0,3),{id:"L4",lane:"H4",title:"d body",atMs:4000,paths:["d/src/lib.rs"],exact:false}];
 clock.now+=10*60_000;
 const limited=await healthRoundV1({root:"/live",origin:"g1-m01",store:"s"},ports(store,clock,{landings:more}),policy as never);
 expect(limited.state).toBe("limited");
 clock.now+=policy.schedule.minimumRoundMinutes*60_000;
 const next=await healthRoundV1({root:"/live",origin:"g1-m01",store:"s"},ports(store,clock,{landings:more,errors:{b:"cannot find value"}}),policy as never);
 expect(next.state).toBe("ran");expect(next.revision.id).toBe("L4");
 expect(store[0]!.rows.find(row=>row.crate==="b")).toMatchObject({sinceRevision:"L3"});
 expect(store[0]!.rows.find(row=>row.crate==="b")!.blame).toEqual(record.rows[0]!.blame);
 const german:string[]=[];
 await healthRoundV1({root:"/live",origin:"g1-m01",store:"s"},{...ports(store,clock,{landings:more}),notice:line=>german.push(line),languages:["de"]},policy as never);
 expect(german[0]).toBe("Kompilier-Gesundheit: nichts zu tun für Revision L4");
}));

test("a round runs only while the machine is idle: busy at the start waits, a job that meets interactive work is stopped and reported yielded (retried later, not covered), and a cancelled round publishes what it has",scratch(async()=>{
 const store:HealthRecordV1[]=[],clock={now:1_000_000},notices:string[]=[];
 const waiting=await healthRoundV1({root:"/live",origin:"g1-m01",store:"s"},{...ports(store,clock,{busy:async()=>true}),notice:line=>notices.push(line)},policy as never);
 expect(waiting.state).toBe("waiting");expect(store).toEqual([]);expect(notices.at(-1)).toContain("the machine is busy");
 let calls=0;const controller=new AbortController();
 const yielding=await healthRoundV1({root:"/live",origin:"g1-m01",store:"s"},{...ports(store,clock,{busy:async()=>++calls>2}),notice:line=>notices.push(line),run:request=>new Promise(done=>{request.signal.addEventListener("abort",()=>done(undefined),{once:true});})},policy as never);
 expect(yielding.state).toBe("waiting");expect(store[0]!.jobs).toEqual([expect.objectContaining({state:"yielded",code:-1})]);
 expect(store[0]!.covered).toEqual({});expect(store[0]!.rows).toEqual([]);
 expect(notices.some(line=>line.includes("stopped because interactive work needs the machine"))).toBe(true);
 expect(yielding.ran).toBe(0);
 expect(yielding.left).toBe(store[0]!.planned);
 const prior=store[0]!,interrupted=prior.jobs[0]!;
 const lastKnown:HealthRowV1={family:interrupted.family,workspace:"Cargo.toml",crate:"(cargo)",status:"broken",firstError:{message:"retained diagnostic"},sinceRevision:prior.revision.id,sinceMs:prior.revision.atMs};
 store[0]={...prior,rows:[lastKnown],covered:{[interrupted.id]:prior.revision.atMs}};
 calls=0;
 const replay=await healthRoundV1({root:"/live",origin:"g1-m01",store:"s"},{...ports(store,clock,{busy:async()=>++calls>2}),run:request=>new Promise(done=>{request.signal.addEventListener("abort",()=>done(undefined),{once:true});})},policy as never);
 expect(replay.state).toBe("waiting");
 expect(replay.record?.rows).toEqual([lastKnown]);
 expect(replay.record?.covered).toEqual({[interrupted.id]:prior.revision.atMs});
 const stop=new AbortController();stop.abort();
 const cancelled=await healthRoundV1({root:"/live",origin:"g1-m02",store:"s"},{...ports(store,clock),signal:stop.signal},policy as never);
 expect(cancelled.state).toBe("cancelled");controller.abort();
 const watch=new AbortController();let polls=0;
 const monitor=healthYieldWatchV1(watch,async()=>++polls>1,async()=>{},readHealthPolicyV1());
 await new Promise(done=>setTimeout(done,0));
 expect(monitor.yielded()).toBe(true);expect(watch.signal.aborted).toBe(true);expect(polls).toBe(policy.schedule.yieldPolls+1);
}));

test("the fleet status merges the records of all machines to the newest revision and prints the broken crates with their probable cause in both languages, the reader and the status command show it, and the schedule command prints its plan and refuses unknown words",scratch(async directory=>{
 const base:HealthRecordV1={version:1,origin:"g1-m01",atMs:2_000_000,revision:{id:"L3",atMs:3000,landings:3},startedAtMs:1_900_000,planned:4,jobs:[{id:"j1",family:"tests",state:"done",crates:4,seconds:2,code:101,atMs:2_000_000}],covered:{j1:3000},counts:{ok:3,broken:1,blocked:0},rows:[{crate:"b",family:"tests",workspace:"Cargo.toml",status:"broken",firstError:{code:"E0425",message:"cannot find value",file:"crates/b/src/lib.rs",line:3},sinceMs:3000,sinceRevision:"L3",blame:{fromMs:0,toMs:3000,windowExact:false,candidates:[{id:"roll-1",lane:"H2",title:"b body",atMs:2000,exact:false}]}}]};
 const other:HealthRecordV1={...base,origin:"g1-m02",atMs:2_100_000,jobs:[{id:"j2",family:"wasm",state:"done",crates:1,seconds:1,code:0,atMs:2_100_000},{id:"j3",family:"wasm",state:"yielded",crates:1,seconds:1,code:-1,atMs:2_100_000}],counts:{ok:1,broken:0,blocked:0},rows:[]};
 const behind:HealthRecordV1={...base,origin:"g1-m03",revision:{id:"L2",atMs:2000,landings:2},rows:[]};
 const section=healthSectionV1([behind,other,base],2_200_000)!;
 expect(validateHealthDocumentV1("Section",section)).toEqual([]);
 expect(section.revision.id).toBe("L3");expect(section.jobs).toEqual({planned:4,done:2,yielded:1,failed:0});expect(section.counts).toEqual({ok:4,broken:1,blocked:0});expect(section.complete).toBe(false);
 expect(section.rows.map(row=>row.crate)).toEqual(["b"]);
 expect(healthSectionV1([],1)).toBeUndefined();
 const english=healthFormatV1(section,"en");
 expect(english[0]).toBe("Compile health at revision L3 (37 min old): 1 broken, 0 blocked, 4 ok over 5 crate checks; 2 of 4 jobs done on 3 machines (round still running)");
 expect(english).toContain("  g1-m03: record of revision L2, 3 min old (behind)");
 expect(english).toContain("  b [tests]: E0425 cannot find value (crates/b/src/lib.rs:3) broken since revision L3");
 expect(english).toContain("    changed by: H2: b body (roll-1, 37 min ago, by path suffix)");
 expect(healthFormatV1(section,"de")[0]).toContain("Kompilier-Gesundheit bei Revision L3");
 expect(healthFormatV1(section,"de").join("\n")).toContain("kaputt seit Revision L3");
 expect(healthFormatV1(undefined,"en")).toEqual(["Compile health: no machine published a record yet (start it: repo fleet schedule --watch)"]);
 const store=join(directory,"store");
 for(const record of [base,other])healthWriteRecordV1(store,record);
 expect((await healthReadRecordsV1(store)).map(record=>record.origin)).toEqual(["g1-m01","g1-m02"]);
 expect(()=>healthWriteRecordV1(store,{...base,origin:""})).toThrow("compile-health-record-invalid");
 const read=await readFleetHealthV1({root:directory,environment:{SEMIO_FLEET_STORE_ROOT:store},now:()=>2_200_000} as never);
 expect((read.health as {revision:{id:string}}).revision.id).toBe("L3");
 const lines:string[]=[];
 expect(await runFleetCliV1(directory,["status","--section=health","--language=en"],{},line=>lines.push(line),{readers:{health:async()=>({health:section})},now:()=>2_200_000})).toBe(0);
 expect(lines.join("\n")).toContain("Compile health at revision L3");
 expect(lines.join("\n")).toContain("changed by: H2: b body");
 const json:string[]=[];
 await runFleetCliV1(directory,["status","--section=health","--json"],{},line=>json.push(line),{readers:{health:async()=>({health:section})},now:()=>2_200_000});
 expect(JSON.parse(json.join("\n")).sections.health.rows[0].crate).toBe("b");
 const usage:string[]=[];
 expect(await runHealthCliV1(directory,["schedule","--bogus","--language=en"],{},line=>usage.push(line))).toBe(2);
 expect(usage[0]).toBe("Usage: repo fleet schedule [--once|--watch|--now] [--plan] [--family=<family>]");
 expect(await runHealthCliV1(directory,["schedule","--once","--watch","--language=de"],{},line=>usage.push(line))).toBe(2);
 expect(usage[1]).toBe("Aufruf: repo fleet schedule [--once|--watch|--now] [--plan] [--family=<Familie>]");
}));
