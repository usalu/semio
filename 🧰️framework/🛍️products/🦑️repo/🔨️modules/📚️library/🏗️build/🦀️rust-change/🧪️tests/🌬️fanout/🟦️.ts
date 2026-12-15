import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {readRustPolicyV1,rustPlanV1,validateRustDocumentV1,type RustGraphV1,type RustScopeV1} from "../../🟦️.ts";
import {rustFanoutLinesV1,rustFanoutV1,rustNativeBatcherV1,rustNativeBatchesV1,rustNativeBoundV1} from "../../🌬️fanout/🟦️.ts";
import {rustGateV1,type RustFleetOutcomeV1,type RustFleetRequestV1} from "../../🚦️gate/🟦️.ts";

const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{mkdirSync(artifacts,{recursive:true});const directory=mkdtempSync(join(artifacts,"semio-rust-fanout-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
const answer=JSON.parse(run.stdout) as {cases:Record<string,{groups:{workspace:string;size:number}[];kind:string;crates:number;maximumGroups:number;maximumCrates:number}>;batches:Record<string,{bound:number;runs:number[][]}>},oracle=answer.cases;
const rulesFor=(over:Readonly<{rounds?:number}>={})=>readRustPolicyV1({...policy,gate:{...policy.gate,maximumCrates:fixture.policy.maximumCrates,groupCrates:fixture.policy.groupCrates,memory:{...policy.gate.memory,capMegabytes:fixture.policy.capMegabytes},fanout:{workers:fixture.policy.workers,rounds:over.rounds??fixture.policy.rounds,native:{crateMegabytes:fixture.policy.crateMegabytes,coalesceMilliseconds:fixture.policy.coalesceMilliseconds}}}}),rules=rulesFor();

const world=(touched:Readonly<Record<string,number>>,dependents:Readonly<Record<string,number>>):Readonly<{graph:RustGraphV1;scope:RustScopeV1}>=>{
 const names:string[]=[],workspaces=new Map<string,string>(),tops:string[]=[],deps:string[]=[];
 for(const [rows,target] of [[touched,tops],[dependents,deps]] as const)for(const [workspace,count] of Object.entries(rows))for(let at=0;at<count;at++){const name=`${target===tops?"t":"d"}${String(names.length).padStart(5,"0")}`;names.push(name);workspaces.set(name,workspace);target.push(name);}
 const index=new Map(names.map(name=>[`crates/${name}`,name] as const));
 return {graph:{directories:new Map(names.map(name=>[name,`crates/${name}`] as const)),byDirectory:index,dependencies:new Map(names.map(name=>[name,[] as string[]] as const)),reverse:new Map<string,string[]>(),workspaces,owners:index},scope:{touched:tops,dependents:deps.map(crate=>({crate,depth:1,via:tops[0]!})),mode:"callers"}};
};

test("the planner partitions like the Python oracle: groups of one workspace of at most the policy size, touched first, and the cap, the fan-out and the refusal follow from the policy numbers",()=>{
 expect(run.status).toBe(0);
 for(const row of fixture.cases){
  const limits=rulesFor((row as {policy?:{rounds?:number}}).policy),{graph,scope}=world(row.touched as unknown as Record<string,number>,row.dependents as unknown as Record<string,number>),groups=rustPlanV1(graph,scope,undefined,limits),expected=oracle[row.id]!,fan=rustFanoutV1({crates:scope.touched.length+scope.dependents.length,groups:groups.length},limits);
  expect([row.id,groups.map(group=>({workspace:group.workspace,size:group.crates.length}))]).toEqual([row.id,expected.groups]);
  expect([row.id,groups.flatMap(group=>group.crates).sort()]).toEqual([row.id,[...scope.touched,...scope.dependents.map(entry=>entry.crate)].sort()]);
  expect([row.id,fan.kind,fan.crates,fan.maximumGroups,fan.maximumCrates]).toEqual([row.id,expected.kind,expected.crates,expected.maximumGroups,expected.maximumCrates]);
  expect(validateRustDocumentV1("Fanout",fan)).toEqual([]);
  expect(fan.parallel).toBe(fan.kind==="fanout"?fixture.policy.workers:limits.gate.parallel);
 }
 expect(oracle["window-frame-alias"]!.groups.length).toBe(377);expect(oracle["window-frame-alias"]!.kind).toBe("fanout");expect(oracle["window-frame-alias-default-rounds"]!.kind).toBe("refused");
 expect(readRustPolicyV1(policy).gate.fanout.rounds*readRustPolicyV1(policy).gate.fanout.workers).toBeGreaterThanOrEqual(377);
 expect(oracle["window-refactor"]!.kind).toBe("fanout");expect(oracle["one-group-too-many"]!.kind).toBe("refused");expect(oracle["fragmented-workspaces"]!.kind).toBe("refused");
 expect(validateRustDocumentV1("Fanout",{kind:"maybe"}).length).toBeGreaterThan(0);
});

test("pending native groups merge per workspace into shared runs bounded by memory exactly like the Python oracle",()=>{
 for(const row of fixture.batches){
  const expected=answer.batches[row.id]!,free=row.free===null?undefined:row.free;
  expect([row.id,rustNativeBoundV1(free,rules)]).toEqual([row.id,expected.bound]);
  expect([row.id,rustNativeBatchesV1(row.groups.map(group=>({...group,crates:group.crates})),expected.bound)]).toEqual([row.id,expected.runs]);
 }
});

test("the native batcher runs one shared cargo at a time for all groups that wait together, hands every group the run it was in, and ends waiting and queued groups when cancelled",async()=>{
 let live=0,peak=0;const calls:string[][]=[],reports:number[]=[],inner=async(request:{group:{crates:readonly string[]}})=>{live++;peak=Math.max(peak,live);calls.push([...request.group.crates]);await new Promise(done=>setTimeout(done,2));live--;return {exitCode:0,output:""};};
 const batcher=rustNativeBatcherV1(inner as never,{limits:rulesFor(),sleep:()=>new Promise(done=>setTimeout(done,5)),report:batch=>reports.push(batch.groups)});
 const group=(id:number,workspace="Cargo.toml")=>({root:"r",overlay:"o",phase:"check" as const,group:{id,crates:["c"+id],jobs:1,workspace}});
 const rows=await Promise.all([0,1,2,3].map(id=>batcher(group(id,id===3?"✏️s/Cargo.toml":"Cargo.toml"))));
 expect(peak).toBe(1);expect(calls).toEqual([["c0","c1","c2"],["c3"]]);expect(reports).toEqual([3,1]);
 expect(rows.map(row=>[row.batch.groups,row.batch.lead])).toEqual([[3,true],[3,false],[3,false],[1,true]]);
 const control=new AbortController(),first=batcher(group(4)),second=batcher({...group(5),signal:control.signal}).then(()=>"ran",error=>(error as Error).message);control.abort();
 await first;expect(await second).toBe("cancelled");
 const rowsOf=[{id:2,worker:"g1-m02",failed:["a","b"]},{id:1,worker:"local",failed:[]},{id:3,worker:"none",failed:[]}];
 expect(rustFanoutLinesV1("en",rowsOf,rules)).toEqual(["Rust gate fan-out: 3 groups, 1 on the fleet, 1 natively, 1 with failing crates","  group 2 (g1-m02): 2 failing: a, b"]);
 expect(rustFanoutLinesV1("de",rowsOf,rules)[1]).toBe("  Gruppe 2 (g1-m02): 2 kaputt: a, b");
});

const small=(fanout:{workers:number;rounds:number},cap=5)=>readRustPolicyV1({...policy,gate:{...policy.gate,maximumCrates:cap,groupCrates:5,parallel:1,fanout}});
const checkout=(directory:string,name:string,edit:Readonly<Record<string,string>>={}):string=>{
 const root=join(directory,name),members=["base",...Array.from({length:29},(_,at)=>"d"+String(at).padStart(2,"0"))];
 write(root,"✏️s/Cargo.toml",`[workspace]\nmembers=[${members.map(member=>JSON.stringify(member)).join(",")}]\nresolver="2"\n`);
 for(const member of members)write(root,`✏️s/${member}/Cargo.toml`,`[package]\nname="${member}"\nversion="0.1.0"\nedition="2021"\n${member==="base"?"":'[dependencies]\nbase={path="../base"}\n'}`);
 write(root,"✏️s/base/src/lib.rs","pub fn one()->u32{1}\n");
 for(const member of members.slice(1))write(root,`✏️s/${member}/src/lib.rs`,"pub fn f()->u32{base::one()}\n");
 for(const [path,text] of Object.entries(edit))write(root,path,text);
 return root;
};
const rename={"✏️s/base/src/lib.rs":"pub fn uno()->u32{1}\n"};
const changeset=()=>({stage:{version:1 as const,id:"s",lane:"H177",title:"t",bases:{},deletes:[]},entries:Object.keys(rename).map(path=>({path,op:"write" as const,base:null,after:createHash("sha256").update(rename[path as keyof typeof rename]).digest("hex"),area:"other"})),bytes:new Map(Object.entries(rename).map(([path,text])=>[path,new TextEncoder().encode(text)]))});
const done=(request:RustFleetRequestV1,errors:Record<string,{code:string;message:string;file:string;line:number}>={}):RustFleetOutcomeV1=>({kind:"done",worker:"g1-m0"+(request.group.id+1),seconds:1,exitCode:Object.keys(errors).length?101:0,errors,built:request.group.crates.filter(crate=>!(crate in errors)),tail:""});
const fleetOf=(track:{live:number;peak:number;requests:RustFleetRequestV1[]},behaviour:(request:RustFleetRequestV1)=>RustFleetOutcomeV1)=>async(request:RustFleetRequestV1):Promise<RustFleetOutcomeV1>=>{track.live++;track.peak=Math.max(track.peak,track.live);track.requests.push(request);await new Promise(finished=>setTimeout(finished,3));try{return behaviour(request);}finally{track.live--;}};

test("a scope above the cap fans out over the fake fleet under the worker bound with progress, a failing group is reported per group, and every group must pass",scratch(async directory=>{
 const live=checkout(directory,"live"),overlay=checkout(directory,"overlay",rename),track={live:0,peak:0,requests:[] as RustFleetRequestV1[]},notices:string[]=[],limits=small({workers:3,rounds:3});
 const passed=await rustGateV1({root:live,overlay,changeset:changeset(),language:"en"},{fleet:fleetOf(track,request=>done(request)),notice:line=>notices.push(line),known:()=>new Map(),environment:{}},limits);
 expect(passed.passed).toBe(true);expect(passed.verdict.dependents.length).toBe(29);
 expect(track.requests.length).toBe(7);expect(track.peak).toBeGreaterThan(1);expect(track.peak).toBeLessThanOrEqual(3);
 expect(notices.some(line=>line.includes("30 crates exceed the cap of 5")&&line.includes("7 groups over up to 3 fleet workers"))).toBe(true);
 expect(notices.filter(line=>line.includes("of 7 groups finished")).length).toBe(7);expect(notices.some(line=>line.startsWith("Rust gate: 7 of 7 groups finished"))).toBe(true);
 expect(passed.lines.join("\n")).toContain("7 groups, 7 on the fleet, 0 natively, 0 with failing crates");
 const broken=new Set(["d03","d17","d28"]),failing=Object.fromEntries([...broken].map(crate=>[crate,{code:"E0425",message:"cannot find function `one`",file:`✏️s/${crate}/src/lib.rs`,line:1}] as const));
 const failed=await rustGateV1({root:live,overlay,changeset:changeset(),language:"en"},{fleet:fleetOf({live:0,peak:0,requests:[]},request=>done(request,Object.fromEntries(request.group.crates.filter(crate=>broken.has(crate)).map(crate=>[crate,failing[crate]!] as const)))),known:()=>new Map(),environment:{}},limits);
 expect(failed.passed).toBe(false);expect(failed.verdict.failures.map(row=>row.crate).sort()).toEqual(["d03","d17","d28"]);
 const text=failed.lines.join("\n");
 expect(text).toContain("3 with failing crates");expect(text).toContain("group 2 (g1-m02): 1 failing: d03");expect(text).toContain("group 5 (g1-m05): 1 failing: d17");expect(text).toContain("group 7 (g1-m07): 1 failing: d28");
 const german=await rustGateV1({root:live,overlay,changeset:changeset(),language:"de"},{fleet:fleetOf({live:0,peak:0,requests:[]},request=>done(request,Object.fromEntries(request.group.crates.filter(crate=>crate==="d03").map(crate=>[crate,failing[crate]!] as const)))),known:()=>new Map(),environment:{}},limits);
 expect(german.lines.join("\n")).toContain("Gruppe 2 (g1-m02): 1 kaputt: d03");
}));

const cargoFail=(crate:string)=>JSON.stringify({reason:"compiler-message",package_id:`path+file:///x/${crate}#0.1.0`,message:{level:"error",message:"cannot find function `one`",code:{code:"E0425"},spans:[{file_name:`✏️s/${crate}/src/lib.rs`,line_start:1,is_primary:true}]}})+"\n";
const cargoBuilt=(crate:string)=>JSON.stringify({reason:"compiler-artifact",package_id:`path+file:///x/${crate}#0.1.0`})+"\n";
test("the groups the fleet cannot take merge into one shared native build per workspace, failures stay attributed per crate and per group, and the output says so; a scope inside the cap does not fan out",scratch(async directory=>{
 const live=checkout(directory,"live"),overlay=checkout(directory,"overlay",rename),notices:string[]=[],limits=readRustPolicyV1({...small({workers:6,rounds:2}),gate:{...small({workers:6,rounds:2}).gate,fanout:{workers:6,rounds:2,native:{crateMegabytes:1,coalesceMilliseconds:20}}}}),state={live:0,peak:0,calls:[] as string[][]};
 const noFleet=async():Promise<RustFleetOutcomeV1>=>({kind:"unavailable",reason:"no-idle-machine",detail:"every worker busy"});
 const broken=new Set(["d03","d17"]);
 const native=async(request:{group:{crates:readonly string[]}})=>{state.live++;state.peak=Math.max(state.peak,state.live);state.calls.push([...request.group.crates]);await new Promise(finished=>setTimeout(finished,2));state.live--;return {exitCode:request.group.crates.some(crate=>broken.has(crate))?101:0,output:request.group.crates.map(crate=>broken.has(crate)?cargoFail(crate):cargoBuilt(crate)).join("")};};
 const result=await rustGateV1({root:live,overlay,changeset:changeset(),language:"en"},{fleet:noFleet,local:native as never,notice:line=>notices.push(line),known:()=>new Map(),environment:{}},limits);
 expect(state.peak).toBe(1);expect(state.calls.length).toBeLessThanOrEqual(2);expect(state.calls.flat().length).toBe(30);
 expect(Math.max(...state.calls.map(call=>call.length))).toBe(29);
 expect(result.passed).toBe(false);expect(result.verdict.failures.map(row=>row.crate).sort()).toEqual(["d03","d17"]);
 expect(notices.some(line=>line.includes("native run")&&line.includes("6 groups, 29 crates"))).toBe(true);
 expect(notices.some(line=>line.includes("run natively, one after another"))).toBe(true);
 const text=result.lines.join("\n");expect(text).toContain("0 on the fleet, 7 natively, 2 with failing crates");expect(text).toContain("group 2 (local): 1 failing: d03");expect(text).toContain("group 5 (local): 1 failing: d17");
 const calm=await rustGateV1({root:live,overlay,changeset:changeset(),language:"en"},{fleet:noFleet,local:(async(request:{group:{crates:readonly string[]}})=>({exitCode:0,output:request.group.crates.map(cargoBuilt).join("")})) as never,known:()=>new Map(),environment:{}},limits);
 expect(calm.passed).toBe(true);
 const faulted=await rustGateV1({root:live,overlay,changeset:changeset(),language:"en"},{fleet:noFleet,local:(async()=>({exitCode:101,output:"error: failed to select a version\n"})) as never,known:()=>new Map(),environment:{}},limits);
 expect(faulted.passed).toBe(false);
 const inside=[] as string[],track={live:0,peak:0,requests:[] as RustFleetRequestV1[]},plain=await rustGateV1({root:live,overlay,changeset:changeset(),language:"en"},{fleet:fleetOf(track,request=>done(request)),notice:line=>inside.push(line),known:()=>new Map(),environment:{}},small({workers:3,rounds:3},100));
 expect(plain.passed).toBe(true);expect(track.peak).toBe(1);expect(inside.some(line=>line.includes("exceed the cap"))).toBe(false);expect(plain.lines.join("\n")).not.toContain("fan-out");
}));

test("more groups than workers x rounds are refused before anything runs with an actionable message in both languages, and a cancelled gate stops dispatching",scratch(async directory=>{
 const live=checkout(directory,"live"),overlay=checkout(directory,"overlay",rename),track={live:0,peak:0,requests:[] as RustFleetRequestV1[]},limits=small({workers:3,rounds:1});
 const english=await rustGateV1({root:live,overlay,changeset:changeset(),language:"en"},{fleet:fleetOf(track,request=>done(request)),known:()=>new Map(),environment:{}},limits);
 expect(track.requests).toEqual([]);expect(english.passed).toBe(false);expect(english.unverified).toBe(true);expect(english.reason).toBe("too-large");expect(english.verdict.reason).toBe("30 crates in 7 groups > 3 groups");
 expect(english.lines.join("\n")).toContain("nothing was run");expect(english.lines.join("\n")).toContain("Split the change");
 const german=await rustGateV1({root:live,overlay,changeset:changeset(),language:"de"},{fleet:fleetOf(track,request=>done(request)),known:()=>new Map(),environment:{}},limits);
 expect(german.lines.join("\n")).toContain("nichts ausgeführt");expect(german.lines.join("\n")).toContain("Die Änderung in Schritte");
 const control=new AbortController(),seen:number[]=[];
 await expect(rustGateV1({root:live,overlay,changeset:changeset(),language:"en"},{fleet:fleetOf(track,request=>{seen.push(request.group.id);control.abort();return done(request);}),signal:control.signal,known:()=>new Map(),environment:{}},small({workers:3,rounds:3}))).rejects.toThrow("cancelled");
 expect(seen).toEqual([0]);
}));
