import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {createHash} from "node:crypto";
import fixture from "./🔣️.json" with {type:"json"};
import policy from "../🔣️.json" with {type:"json"};
import texts from "../📖️texts/🔣️.json" with {type:"json"};
import {brokenParseCargoV1,brokenWriteBoardV1} from "../../💥️broken/🟦️.ts";
import {readRustPolicyV1,rustArgumentsV1,rustClassifyV1,rustClosureV1,rustGraphV1,rustJobsV1,rustPlanV1,rustVerdictV1,validateRustDocumentV1,type RustErrorV1,type RustScopeV1} from "../🟦️.ts";
import {type TestFileCapacityV1} from "../../🔬️test-file/🛂️capacity/🟦️.ts";
import {rustDoorArgumentsV1,rustDoorV1,rustFleetPortV1,rustGateV1,rustLocalCoresV1,rustLocalGrantedV1,rustKnownBrokenV1,rustLinesV1,rustScopeOfV1,rustSpawnV1,rustTailV1,type RustFleetOutcomeV1,type RustFleetRequestV1} from "../🚦️gate/🟦️.ts";
import {rustDecideV1,rustHeldLinesV1,rustHeldReadV1,rustHeldWriteV1,rustInterfaceDigestV1,rustPublishOutcomeV1,rustRefusalRowV1,rustSharedV1,type RustHeldRowV1} from "../🛡️guard/🟦️.ts";
import {runRustChangeCliV1} from "../⌨️command/🟦️.ts";
import {rustChangedNamesV1,rustSurfaceV1} from "../🔭️surface/🟦️.ts";
import {storeGateV1} from "../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";

const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();
const settled=async(store:string):Promise<string>=>{mkdirSync(store,{recursive:true});await storeGateV1.settle(store);return store;};
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{mkdirSync(artifacts,{recursive:true});const directory=mkdtempSync(join(artifacts,"semio-rust-change-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const workspace=(directory:string,name:string,edit:Readonly<Record<string,string>>={}):string=>{const root=join(directory,name);for(const [path,text] of Object.entries(fixture.workspace))write(root,path,text);for(const [path,text] of Object.entries(edit))write(root,path,text);return root;};
const python=(file:string)=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle.py"),file],{encoding:"utf8"});expect(run.status).toBe(0);return JSON.parse(run.stdout) as {reverse:Record<string,{direct:string[];closure:[string,number][]}>;surface:Record<string,string[]>;jobs:number[];decisions:string[];shared:boolean[]};};
const edits=fixture.edits as unknown as readonly Readonly<{id:string;files:Record<string,string>;mode:string;dependents:string[];broken:string[];touched?:string[]}>[];
const oracle=python(join(import.meta.dir,"🔣️.json"));
const changeset=(root:string,edit:Readonly<Record<string,string>>)=>({stage:{version:1 as const,id:"stage",lane:"H177",title:"t",bases:{},deletes:[]},entries:Object.keys(edit).map(path=>({path,op:"write" as const,base:existsSync(join(root,path))?createHash("sha256").update(readFileSync(join(root,path))).digest("hex"):null,after:createHash("sha256").update(edit[path]!).digest("hex"),area:"other"})),bytes:new Map(Object.entries(edit).map(([path,text])=>[path,new TextEncoder().encode(text)] as const))});
const scopeOf=(directory:string,edit:Readonly<Record<string,string>>)=>{const live=workspace(directory,"live"),overlay=workspace(directory,"overlay",edit);return {live,overlay,...rustScopeOfV1({root:live,overlay,entries:Object.keys(edit).map(path=>({path,op:"write" as const})),bytes:new Map(Object.entries(edit).map(([path,text])=>[path,new TextEncoder().encode(text)] as const))})};};

test("every text has both languages, the policy has its version and the schema accepts a verdict and a held record and rejects mutations",()=>{
 for(const row of Object.values(texts.messages))expect(row.en.length>0&&row.de.length>0).toBe(true);
 expect(readRustPolicyV1(policy).version).toBe(1);
 expect(()=>readRustPolicyV1({version:2})).toThrow();
 const verdict={status:"failed",touched:["base"],dependents:["mid"],failures:[{crate:"mid",role:"dependent",via:["base"],error:{code:"E0425",message:"cannot find",file:"✏️s/mid/src/lib.rs",line:2}}],blocked:[],groups:[{crates:2,worker:"g1-m01",seconds:3.5}]};
 expect(validateRustDocumentV1("Verdict",verdict)).toEqual([]);
 expect(validateRustDocumentV1("Verdict",{...verdict,status:"maybe"}).length).toBeGreaterThan(0);
 expect(validateRustDocumentV1("Verdict",{...verdict,extra:1}).length).toBeGreaterThan(0);
 const held={version:1,origin:"g1-m01",atMs:5,rows:[{id:"a",kind:"held",author:"g1-m01",lane:"H1",crate:"base",atMs:5,failures:[]}]};
 expect(validateRustDocumentV1("Held",held)).toEqual([]);
 expect(validateRustDocumentV1("Held",{...held,rows:[{...held.rows[0],kind:"lost"}]}).length).toBeGreaterThan(0);
});

test("the reverse-dependency table of the workspace equals the fixture and the independent Python oracle (dev-dependencies count, the lone crate has none)",scratch(directory=>{
 const graph=rustGraphV1(workspace(directory,"live"));
 expect([...graph.directories.keys()].sort()).toEqual(["app","base","glob","lone","mid","tester","top"]);
 for(const crate of graph.directories.keys()){
  const got={direct:graph.reverse.get(crate)??[],closure:rustClosureV1(graph,[crate]).map(row=>[row.crate,row.depth])};
  expect(got).toEqual(oracle.reverse[crate]! as never);
  if(crate in fixture.reverse)expect(got).toEqual((fixture.reverse as Record<string,unknown>)[crate]! as never);
 }
 expect(rustClosureV1(graph,["base"]).find(row=>row.crate==="top")).toEqual({crate:"top",depth:2,via:"base"});
}));

test("cargo metadata (third party) lists the same workspace dependencies as the manifest index",scratch(directory=>{
 const root=workspace(directory,"live"),probe=spawnSync("cargo",["--version"],{encoding:"utf8"});
 if(probe.status!==0)return;
 const run=spawnSync("cargo",["metadata","--no-deps","--offline","--format-version","1"],{cwd:join(root,"✏️s"),encoding:"utf8",env:{...process.env,CARGO_TARGET_DIR:join(directory,"target")}});
 expect(run.status).toBe(0);
 const metadata=JSON.parse(run.stdout) as {packages:{name:string;dependencies:{name:string}[]}[]},graph=rustGraphV1(root);
 for(const row of metadata.packages)expect([...new Set(row.dependencies.map(dependency=>dependency.name))].sort()).toEqual([...graph.dependencies.get(row.name)!]);
}));

test("changed public names equal the fixture, the Python oracle on the simple sources, and a comment or spacing change changes nothing",()=>{
 for(const row of fixture.surface){
  const got=rustChangedNamesV1(rustSurfaceV1(row.before).items,rustSurfaceV1(row.after).items);
  expect([row.id,got]).toEqual([row.id,row.changed]);
  if(row.oracle)expect([row.id,oracle.surface[row.id]]).toEqual([row.id,row.changed]);
 }
 expect(rustSurfaceV1("pub fn a( {").unreadable).toBe(true);
 expect(rustSurfaceV1("pub use base::*;\npub use crate::x::*;\n").globs).toEqual(["base"]);
});

test("a removed probe print, a body edit of a generic or async function and a removed private import are body-only; a changed signature is not",scratch(directory=>{
 const graph=rustGraphV1(workspace(directory,"live")),path="✏️s/base/src/lib.rs",encode=(text:string)=>new TextEncoder().encode(text);
 const classify=(before:string,after:string)=>rustClassifyV1({graph,paths:[path],before:()=>encode(before),after:()=>encode(after),items:()=>[]})[0]!;
 const head="use crate::unused::LAST;\npub struct S;\npub fn big<T:Copy>(x:T)->T{eprintln!(\"[TRACE] {}\",1);x}\nimpl S{pub async fn run(&self)->u32{println!(\"x\");1}}\n";
 const quiet="pub struct S;\npub fn big<T:Copy>(x:T)->T{x}\nimpl S{pub async fn run(&self)->u32{1}}\n";
 const probe=classify(head,quiet);
 expect([probe.bodyOnly,probe.resolved,probe.names,probe.reasons]).toEqual([true,true,[],[]]);
 const signature=classify(quiet,quiet.replace("->T{x}","->T{x}").replace("T:Copy","T:Clone"));
 expect([signature.bodyOnly,signature.names]).toEqual([false,["big"]]);
 const method=classify(quiet,quiet.replace("&self)->u32","&self)->u64"));
 expect([method.bodyOnly,method.names]).toEqual([false,["S","run"]]);
}));

test("the scope of each edit: body-only edits touch nothing else, known names reach the dependents that mention them (re-exports, globs and tests included), a manifest reaches all, and cargo itself finds nothing broken outside the scope",scratch(directory=>{
 const baseline=workspace(directory,"baseline"),cargo=spawnSync("cargo",["check","--tests","--offline","--message-format=json"],{cwd:join(baseline,"✏️s"),encoding:"utf8",maxBuffer:64*1024*1024,env:{...process.env,CARGO_TARGET_DIR:join(directory,"target")}}).status===0;
 for(const edit of edits){
  const dir=join(directory,edit.id),{scope,overlay}=scopeOf(dir,edit.files);
  expect([edit.id,scope.mode]).toEqual([edit.id,edit.mode]);
  expect([edit.id,scope.dependents.map(row=>row.crate).sort()]).toEqual([edit.id,edit.dependents]);
  expect(scope.touched).toEqual(edit.touched??["base"]);
  if(!cargo)continue;
  const run=spawnSync("cargo",["check","--tests","--keep-going","--offline","--message-format=json"],{cwd:join(overlay,"✏️s"),encoding:"utf8",maxBuffer:64*1024*1024,env:{...process.env,CARGO_TARGET_DIR:join(directory,"target")}}),parsed=brokenParseCargoV1(run.stdout,[join(overlay,"✏️s")]);
  const broken=[...parsed.errors.keys()].sort(),inScope=new Set([...scope.touched,...scope.dependents.map(row=>row.crate)]);
  expect([edit.id,broken.filter(crate=>!inScope.has(crate))]).toEqual([edit.id,[]]);
  expect([edit.id,broken]).toEqual([edit.id,edit.broken]);
 }
}));

test("the scope of a manifest change is the whole closure whatever the cap and a deleted public file names its items",scratch(directory=>{
 const live=workspace(directory,"live"),overlay=workspace(directory,"overlay");
 const small={...readRustPolicyV1(policy),gate:{...policy.gate,maximumCrates:3}} as never;
 const result=rustScopeOfV1({root:live,overlay,entries:[{path:"✏️s/base/Cargo.toml",op:"write"}],bytes:new Map([["✏️s/base/Cargo.toml",new TextEncoder().encode(fixture.workspace["✏️s/base/Cargo.toml"]+"[features]\nx=[]\n")]])},undefined,small);
 expect(result.scope.mode).toBe("closure");expect(result.scope.unverified).toBeUndefined();expect(result.scope.touched.length+result.scope.dependents.length).toBe(6);
 const gone=rustScopeOfV1({root:live,overlay,entries:[{path:"✏️s/base/src/lib.rs",op:"delete"}],bytes:new Map()});
 expect(gone.scope.dependents.map(row=>row.crate).sort()).toEqual(["app","glob","mid","tester","top"]);
}));

test("jobs follow the memory cap (Python oracle), groups put the touched crates first and chunk by the group size, and the command line names every crate",()=>{
 expect(fixture.jobs.map(row=>rustJobsV1(row.free===null?undefined:row.free))).toEqual(oracle.jobs);
 const crates=Array.from({length:60},(_,at)=>`c${String(at).padStart(2,"0")}`),index={byDirectory:new Map(crates.map(name=>[`✏️s/${name}`,name] as const)),dependencies:new Map(crates.map(name=>[name,[] as string[]] as const))};
 const graph={directories:new Map(crates.map(name=>[name,`✏️s/${name}`] as const)),byDirectory:index.byDirectory,dependencies:index.dependencies,reverse:new Map<string,string[]>(),workspaces:new Map(crates.map(name=>[name,"Cargo.toml"] as const)),owners:index.byDirectory};
 const scope:RustScopeV1={touched:["c00","c01"],dependents:crates.slice(2).map(crate=>({crate,depth:1,via:"c00"})),mode:"callers"};
 const groups=rustPlanV1(graph,scope,undefined);
 expect(groups.map(group=>group.crates.length)).toEqual([2,24,24,10]);
 expect(groups[0]!.crates).toEqual(["c00","c01"]);
 expect(groups.flatMap(group=>group.crates).sort()).toEqual(crates);
 expect(rustArgumentsV1({id:0,crates:["a","b"],jobs:3,workspace:"Cargo.toml"},"check")).toEqual(["cargo","--store=shared","--configuration=prototype","--","check","--keep-going","--tests","--message-format=json","--jobs","3","-p","a","-p","b"]);
});

test("the verdict names every failing dependent with its first error and the touched crate it depends on; a failure the fleet board already lists is not counted; blocked crates and cargo faults are reported; an unverifiable scope is unverified",()=>{
 const scope:RustScopeV1={touched:["base"],dependents:[{crate:"mid",depth:1,via:"base"},{crate:"top",depth:2,via:"base"},{crate:"app",depth:2,via:"base"}],mode:"callers"};
 const error=(code:string,file:string):RustErrorV1=>({code,message:"cannot find function `one` in crate `base`",file,line:2});
 const errors=new Map<string,RustErrorV1>([["mid",error("E0425","✏️s/mid/src/lib.rs")],["top",error("E0425","✏️s/top/src/lib.rs")]]),built=new Set(["base"]);
 const failed=rustVerdictV1({scope,errors,built,faults:[],groups:[]});
 expect(failed.status).toBe("failed");
 expect(failed.failures.map(row=>[row.crate,row.role,row.via])).toEqual([["mid","dependent",["base"]],["top","dependent",["base"]]]);
 expect(failed.blocked).toEqual(["app"]);
 expect(validateRustDocumentV1("Verdict",failed)).toEqual([]);
 const old=rustVerdictV1({scope,errors,built,faults:[],groups:[],known:new Map<string,RustErrorV1>([["mid",error("E0425","✏️s/mid/src/lib.rs")],["top",error("E0425","✏️s/top/src/lib.rs")]])});
 expect(old.status).toBe("passed");expect(old.failures.every(row=>row.preexisting===true)).toBe(true);
 const partly=rustVerdictV1({scope,errors,built,faults:[],groups:[],known:new Map<string,RustErrorV1>([["mid",error("E0425","✏️s/mid/src/lib.rs")]])});
 expect(partly.status).toBe("failed");
 expect(rustVerdictV1({scope,errors:new Map<string,RustErrorV1>(),built,faults:["base: exit 101 failed to parse manifest"],groups:[]}).failures[0]!.crate).toBe("(cargo)");
 expect(rustVerdictV1({scope:{...scope,unverified:"600 crates > 400"},errors:new Map<string,RustErrorV1>(),built:new Set<string>(),faults:[],groups:[]}).status).toBe("unverified");
 const lines=rustLinesV1("en",scope,failed),german=rustLinesV1("de",scope,failed);
 expect(lines.join("\n")).toContain("mid: E0425 cannot find function");
 expect(lines.join("\n")).toContain("a dependent of base no longer compiles");
 expect(german.join("\n")).toContain("übersetzt nicht mehr");
});

const fakeFleet=(behaviour:(request:RustFleetRequestV1)=>RustFleetOutcomeV1|Promise<RustFleetOutcomeV1>,track?:{live:number;peak:number;requests:RustFleetRequestV1[]})=>async(request:RustFleetRequestV1):Promise<RustFleetOutcomeV1>=>{
 if(track){track.live++;track.peak=Math.max(track.peak,track.live);track.requests.push(request);}
 await new Promise(done=>setTimeout(done,1));
 try{return await behaviour(request);}finally{if(track)track.live--;}
};
const done=(request:RustFleetRequestV1,errors:Record<string,RustErrorV1>={}):RustFleetOutcomeV1=>({kind:"done",worker:"g1-m0"+(request.group.id+1),seconds:1.5,exitCode:Object.keys(errors).length?101:0,errors,built:request.group.crates.filter(crate=>!(crate in errors)),tail:""});

test("the gate runs the touched crates first, then the dependents fanned out under the parallel limit, and refuses a rename that missed a caller naming mid, top and tester before anything is applied",scratch(async directory=>{
 const live=workspace(directory,"live"),edit=edits.find(row=>row.id==="rename")!.files,overlay=workspace(directory,"overlay",edit),track={live:0,peak:0,requests:[] as RustFleetRequestV1[]},notices:string[]=[];
 const small=({...readRustPolicyV1(policy),gate:{...policy.gate,groupCrates:1,parallel:2}}) as never;
 const broken=new Set(["mid","top","tester"]);
 const result=await rustGateV1({root:live,overlay,changeset:changeset(live,edit),language:"en"},{fleet:fakeFleet(request=>done(request,Object.fromEntries(request.group.crates.filter(crate=>broken.has(crate)).map(crate=>[crate,{code:"E0425",message:"cannot find function `one` in crate `base`",file:`✏️s/${crate}/src/lib.rs`,line:2}] as const))),track),notice:line=>notices.push(line),now:(()=>{let at=0;return()=>(at+=1000);})(),environment:{}},small);
 expect(result.passed).toBe(false);expect(result.verdict.status).toBe("failed");
 expect(result.verdict.failures.map(row=>row.crate).sort()).toEqual(["mid","tester","top"]);
 expect(track.requests[0]!.group.crates).toEqual(["base"]);
 expect(track.requests.length).toBe(5);expect(track.peak).toBe(2);
 expect(result.lines.join("\n")).toContain("tester");
 expect(notices.filter(line=>line.includes("started")).length).toBe(5);
 expect(validateRustDocumentV1("Verdict",result.verdict)).toEqual([]);
}));

test("a body-only edit checks the touched crate alone, a touched crate that does not compile stops the dependents, a group no worker takes runs here with a notice, and a cancelled gate stops",scratch(async directory=>{
 const live=workspace(directory,"live"),bodyEdit=edits[0]!.files,overlay=workspace(directory,"overlay",bodyEdit),track={live:0,peak:0,requests:[] as RustFleetRequestV1[]};
 const body=await rustGateV1({root:live,overlay,changeset:changeset(live,bodyEdit),language:"de"},{fleet:fakeFleet(request=>done(request),track),environment:{}});
 expect(body.passed).toBe(true);expect(track.requests.map(request=>request.group.crates)).toEqual([["base"]]);
 const renameEdit=edits.find(row=>row.id==="rename")!.files,second=workspace(directory,"overlay2",renameEdit),notices:string[]=[],requests:RustFleetRequestV1[]=[];
 const stopped=await rustGateV1({root:live,overlay:second,changeset:changeset(live,renameEdit),language:"en"},{fleet:fakeFleet(request=>{requests.push(request);return done(request,{base:{code:"E0599",message:"no method",file:"✏️s/base/src/lib.rs",line:1}});}),notice:line=>notices.push(line),environment:{}});
 expect(stopped.passed).toBe(false);expect(requests.length).toBe(1);expect(notices.some(line=>line.includes("dependents are not checked"))).toBe(true);
 expect(stopped.verdict.failures[0]!.role).toBe("touched");
 const localRuns:string[]=[],local=await rustGateV1({root:live,overlay,changeset:changeset(live,bodyEdit),language:"en"},{fleet:async()=>({kind:"unavailable",reason:"busy",detail:"no idle worker"}),local:async request=>{localRuns.push(request.group.crates.join(","));return {exitCode:0,output:JSON.stringify({reason:"compiler-artifact",package_id:"path+file:///x/base#0.1.0"})+"\n"};},notice:line=>notices.push(line),environment:{}});
 expect(local.passed).toBe(true);expect(localRuns).toEqual(["base"]);expect(notices.some(line=>line.includes("runs here"))).toBe(true);

 const noWorker=async()=>({kind:"unavailable" as const,reason:"no-idle-machine",detail:"every worker busy"}),ok=JSON.stringify({reason:"compiler-artifact",package_id:"path+file:///x/base#0.1.0"})+"\n",seen:{environment?:Readonly<Record<string,string>>;at:number}[]=[];
 const slowGrant:TestFileCapacityV1=async(_suite,_environment,body,_cargo,wait)=>{await new Promise(done=>setTimeout(done,25));expect(wait?.milliseconds).toBeUndefined();return body({environment:{SEMIO_TEST_GRANT:"g1"},megabytes:1});};
 const waited:string[]=[],granted=await rustGateV1({root:live,overlay,changeset:changeset(live,bodyEdit),language:"en"},{fleet:noWorker,local:rustLocalGrantedV1({capacity:slowGrant,pollMilliseconds:5,spawn:async request=>{seen.push({...request.environment?{environment:request.environment}:{},at:Date.now()});return {exitCode:0,output:ok};}}),notice:line=>waited.push(line),environment:{}});
 expect(granted.passed).toBe(true);expect(seen.length).toBe(1);expect(seen[0]!.environment).toEqual({SEMIO_TEST_GRANT:"g1"});expect(waited.some(line=>line.includes("waits for a capacity grant"))).toBe(true);
 const starvedGrant:TestFileCapacityV1=async(_suite,_environment,body,_cargo,wait)=>{expect(wait?.milliseconds).toBeUndefined();await new Promise(done=>setTimeout(done,300));return body({environment:{SEMIO_TEST_GRANT:"g2"},megabytes:1});};
 const spawned:string[]=[],queued:string[]=[],late=await rustGateV1({root:live,overlay,changeset:changeset(live,bodyEdit),language:"en"},{fleet:noWorker,local:rustLocalGrantedV1({capacity:starvedGrant,pollMilliseconds:20,spawn:async request=>{spawned.push(request.group.crates.join(","));return {exitCode:0,output:ok};}}),notice:line=>queued.push(line),environment:{}});
 expect(late.passed).toBe(true);expect(spawned).toEqual(["base"]);expect(queued.filter(line=>line.includes("waits for a capacity grant")).length).toBeGreaterThan(1);expect(queued.some(line=>line.includes("not run")||line.includes("no capacity grant within"))).toBe(false);
 const stop=new AbortController(),parked:TestFileCapacityV1=(_suite,_environment,_body,_cargo,wait)=>new Promise((_,reject)=>{wait!.signal!.addEventListener("abort",()=>reject(Error("capacity-wait-cancelled")),{once:true});});
 setTimeout(()=>stop.abort(),60);
 await expect(rustGateV1({root:live,overlay,changeset:changeset(live,bodyEdit),language:"en"},{fleet:noWorker,local:rustLocalGrantedV1({capacity:parked,pollMilliseconds:10,spawn:async()=>({exitCode:0,output:ok})}),signal:stop.signal,notice:()=>{},environment:{}})).rejects.toThrow();
 const control=new AbortController();control.abort();
 await expect(rustGateV1({root:live,overlay,changeset:changeset(live,bodyEdit),language:"en"},{fleet:fakeFleet(request=>done(request)),signal:control.signal,environment:{}})).rejects.toThrow("cancelled");
}));

test("a cargo run that exits non-zero without a compile error to name is a fault in its own words (exit code, the cargo line behind a long diagnostic), never 'done, 0 failing crates' followed by 'a changed crate does not compile'; German on request",scratch(async directory=>{
 const live=workspace(directory,"live"),bodyEdit=edits[0]!.files,overlay=workspace(directory,"overlay",bodyEdit);
 const warning=JSON.stringify({reason:"compiler-message",package_id:"path+file:///x/base#0.1.0",message:{level:"warning",message:"unused error handler failed ".repeat(40),spans:[]}}),cargoLine="error: failed to run custom build command for `ring v0.17`",oneError=JSON.stringify({reason:"compiler-message",package_id:"path+file:///x/base#0.1.0",message:{level:"error: internal compiler error",message:"panicked at lib.rs:1",spans:[]}});
 const output=[warning,warning,oneError,"   Compiling base",cargoLine,"Caused by: no space left on device"].join("\n")+"\n";
 const tail=rustTailV1(output);
 expect(tail).toContain("panicked at lib.rs:1");expect(tail).toContain("failed to run custom build command");expect(tail).toContain("no space left");expect(tail).not.toContain("unused error handler");expect(tail.length).toBeLessThan(900);
 expect(rustTailV1("")).toBe("");
 for(const language of ["en","de"] as const){
  const notices:string[]=[],result=await rustGateV1({root:live,overlay,changeset:changeset(live,bodyEdit),language},{fleet:async()=>({kind:"unavailable",reason:"no-idle-machine",detail:"busy"}),local:async()=>({exitCode:1,output}),notice:line=>notices.push(line),environment:{}});
  expect(result.passed).toBe(false);expect(result.verdict.failures[0]!.crate).toBe("(cargo)");
  const all=[...notices,...result.lines].join("\n");
  expect(all).toContain("exit 1");expect(all).toContain("no space left");expect(all).not.toContain("0 failing crates");expect(all).not.toContain("0 kaputte Crates");expect(all).not.toContain(language==="en"?"does not compile":"übersetzt nicht");
  expect(notices.some(line=>line.includes(language==="en"?"named no failing crate":"keinen kaputten Crate"))).toBe(true);
 }
}));

test("a cargo killed by a signal (the memory watchdog, the disk guard) is reported by its signal, not as a plain exit 1 that blames the change; a real child that kills itself shows it",scratch(async directory=>{
 const live=workspace(directory,"live"),bodyEdit=edits[0]!.files,overlay=workspace(directory,"overlay",bodyEdit);
 for(const language of ["en","de"] as const){
  const notices:string[]=[],result=await rustGateV1({root:live,overlay,changeset:changeset(live,bodyEdit),language},{fleet:async()=>({kind:"unavailable",reason:"no-idle-machine",detail:"busy"}),local:async()=>({exitCode:1,signal:"SIGKILL",output:"   Compiling base\n"}),notice:line=>notices.push(line),environment:{}});
  expect(result.passed).toBe(false);expect([...notices,...result.lines].join("\n")).toContain("SIGKILL");
 }
 if(process.platform==="win32")return;
 const script=join(directory,"killed.sh");write(directory,"killed.sh","#!/bin/sh\nkill -9 $$\n");spawnSync("chmod",["+x",script]);
 const before=process.env[policy.gate.binaryVariable];process.env[policy.gate.binaryVariable]=script;
 try{
  const group={id:0,crates:["base"],jobs:1,workspace:"Cargo.toml"},run=await rustSpawnV1({root:live,overlay,group,phase:"check"});
  expect(run.signal).toBe("SIGKILL");expect(run.exitCode).not.toBe(0);
 }finally{if(before===undefined)delete process.env[policy.gate.binaryVariable];else process.env[policy.gate.binaryVariable]=before;}
}));

test("the suites run only on request, only for the touched crates and only after the check passed",scratch(async directory=>{
 const live=workspace(directory,"live"),edit=edits[0]!.files,overlay=workspace(directory,"overlay",edit),phases:string[]=[],local:string[]=[];
 const run=(environment:NodeJS.ProcessEnv)=>rustGateV1({root:live,overlay,changeset:changeset(live,edit),language:"en"},{fleet:async request=>request.phase==="check"?(phases.push("check"),done(request)):{kind:"unavailable",reason:"phase",detail:""},local:async request=>{local.push(request.phase+":"+request.group.crates.join(","));return {exitCode:0,output:""};},environment});
 await run({});expect(local).toEqual([]);
 await run({SEMIO_LAND_RUST_SUITES:"1"});expect(local).toEqual(["suites:base"]);
}));

test("the interface digest ignores unobservable bodies and test files and sees signatures, private items, manifests and build scripts; the guard decision equals the oracle table and the shared rule equals the oracle",()=>{
 const rs=(name:string,text:string)=>({name,bytes:new TextEncoder().encode(text)});
 const base=[rs("Cargo.toml","[package]\nname=\"a\"\n"),rs("src/lib.rs","pub fn a()->u32{1}\nfn p()->u32{1}\n"),rs("tests/t.rs","fn t(){}\n")],digest=(files:typeof base)=>rustInterfaceDigestV1(files);
 const same=digest(base);
 expect(digest([base[0]!,rs("src/lib.rs","pub fn a()->u32{2}\nfn p()->u32{3}\n"),rs("tests/t.rs","fn t(){assert!(true);}\n")])).toBe(same);
 for(const [name,files] of Object.entries({signature:[base[0]!,rs("src/lib.rs","pub fn a()->u64{1}\nfn p()->u32{1}\n"),base[2]!],private:[base[0]!,rs("src/lib.rs","pub fn a()->u32{1}\nfn p()->u64{1}\n"),base[2]!],manifest:[rs("Cargo.toml","[package]\nname=\"a\"\n[features]\nx=[]\n"),base[1]!,base[2]!],build:[...base,rs("build.rs","fn main(){}\n")]}))expect([name,digest(files)===same]).toEqual([name,false]);
 expect(fixture.decisions.map(row=>rustDecideV1({shared:row.shared,before:row.before,after:row.after,...row.check===null?{}:{check:row.check as "passed"}}))).toEqual(oracle.decisions as never);
 const graph=rustGraphV1(workspaceSync());
 expect(graph.reverse.get("base")).toEqual(["glob","mid","tester"]);
 expect(rustSharedV1(graph,"base")).toBe(false);
 expect(rustSharedV1(graph,"base",{...readRustPolicyV1(policy),shared:{...policy.shared,declared:["base"]}} as never)).toBe(true);
 expect(rustSharedV1(graph,"base",{...readRustPolicyV1(policy),shared:{...policy.shared,directDependentsThreshold:3}} as never)).toBe(true);
 expect(rustSharedV1(graph,"base",{...readRustPolicyV1(policy),shared:{...policy.shared,directDependentsThreshold:3,exempt:["base"]}} as never)).toBe(false);
 expect(fixture.shared.map(row=>rustSharedV1({reverse:new Map([["x",Array.from({length:row.direct},(_,at)=>"u"+at)]])} as never,"x",{...readRustPolicyV1(policy),shared:{...policy.shared,declared:row.declared?["x"]:[],exempt:row.exempt?["x"]:[]}} as never))).toEqual(oracle.shared);
});
function workspaceSync():string{const root=mkdtempSync(join(artifacts,"semio-rust-change-g-"));for(const [path,text] of Object.entries(fixture.workspace))write(root,path,text);process.on("exit",()=>rmSync(root,{recursive:true,force:true}));return root;}

test("held and refused changes are written atomically per machine, newest first, replaced by id, dropped after their time to live, skipped when invalid, and shown in both languages with author, crate and the first failure",scratch(async directory=>{
 const store=await settled(join(directory,"store")),row=(id:string,atMs:number,kind:"held"|"refused"):RustHeldRowV1=>({id,kind,author:"g1-m07",lane:"H12",crate:"base",atMs,failures:[{crate:"mid",role:"dependent",via:["base"],error:{code:"E0425",message:"cannot find function `one`",file:"✏️s/mid/src/lib.rs",line:2}}]});
 rustHeldWriteV1(store,"g1-m07",row("a",1000,"held"),1000);
 const file=rustHeldWriteV1(store,"g1-m07",row("b",2000,"refused"),2000);
 rustHeldWriteV1(store,"g1-m07",row("a",3000,"refused"),3000);
 const records=rustHeldReadV1(store,3000);
 expect(records.length).toBe(1);expect(records[0]!.rows.map(item=>[item.id,item.kind])).toEqual([["a","refused"],["b","refused"]]);
 expect(validateRustDocumentV1("Held",JSON.parse(readFileSync(file,"utf8")))).toEqual([]);
 expect(rustHeldReadV1(store,3000+policy.held.timeToLiveMinutes*60000+1)).toEqual([]);
 writeFileSync(join(store,"v1","origins","g1-m07","held.json"),"{not json");
 write(store,"v1/origins/g1-m08/held.json",JSON.stringify({version:1,origin:"g1-m08",atMs:1,rows:[{id:"x",kind:"nope"}]}));
 expect(rustHeldReadV1(store,3000)).toEqual([]);
 rustHeldWriteV1(store,"g1-m07",row("c",9000,"held"),9000);
 const en=rustHeldLinesV1(rustHeldReadV1(store,9000+120000),9000+120000,"en"),de=rustHeldLinesV1(rustHeldReadV1(store,9000+120000),9000+120000,"de");
 expect(en[0]).toBe("Held and refused changes: 1");
 expect(en[1]).toContain("held base by g1-m07 (H12) 2 min ago: mid: E0425 cannot find function `one` (✏️s/mid/src/lib.rs:2)");
 expect(de[1]).toContain("von g1-m07 (H12) vor 2 min");
 expect(rustHeldLinesV1([],0,"de")[0]).toContain("keine");
}));

test("the command lists the dependents of a crate (digest, shared note, limit), the callers of the public names of a file among the direct dependents, the held changes, and answers unknown targets and usage errors; German on request",scratch(async directory=>{
 const root=workspace(directory,"live"),out:string[]=[],say=(line:string)=>{out.push(line);},now=()=>0;
 expect(await runRustChangeCliV1(root,["--dependents","base","--language=en"],{},say,{now})).toBe(0);
 expect(out[0]).toMatch(/^base: 3 direct dependents, 5 in total, interface digest [0-9a-f]{16}$/u);
 expect(out.slice(1)).toEqual(["  1 glob (✏️s/glob)","  1 mid (✏️s/mid)","  1 tester (✏️s/tester)","  2 app (✏️s/app)","  2 top (✏️s/top)"]);
 out.length=0;
 expect(await runRustChangeCliV1(root,["--dependents","base","--direct","--limit","2","--language=en"],{},say,{now})).toBe(0);
 expect(out.slice(1)).toEqual(["  1 glob (✏️s/glob)","  1 mid (✏️s/mid)","  ... 1 more (raise --limit)"]);
 out.length=0;
 expect(await runRustChangeCliV1(root,["--dependents","✏️s/base/src/lib.rs","--language=en"],{},say,{now})).toBe(0);
 expect(out.join("\n")).toContain("callers of its public names among the direct dependents");
 expect(out.join("\n")).toContain("  one: 2 crates mid, tester");
 expect(out.join("\n")).toContain("  Cfg: 1 crates mid");
 out.length=0;
 expect(await runRustChangeCliV1(root,["--dependents","base","--json","--language=en"],{},say,{now})).toBe(0);
 expect((JSON.parse(out[0]!) as {total:number;shared:boolean}).total).toBe(5);
 out.length=0;
 expect(await runRustChangeCliV1(root,["dependents","missing","--language=de"],{},say,{now})).toBe(1);expect(out[0]).toBe("Kein Crate für missing gefunden.");
 out.length=0;
 expect(await runRustChangeCliV1(root,["--dependents","--language=en"],{},say,{now})).toBe(2);expect(out[0]).toContain("Usage: repo affected --dependents");
 out.length=0;
 const store=await settled(join(directory,"store"));rustHeldWriteV1(store,"g1-m07",{id:"a",kind:"held",author:"g1-m07",lane:"H12",crate:"base",atMs:0,failures:[]},0);
 expect(await runRustChangeCliV1(root,["held","--language=en"],{},say,{now,store})).toBe(0);expect(out[0]).toBe("Held and refused changes: 1");
}));

test("a refused landing goes on the board with its lane, author machine, crate and the failing dependents, an unverified one carries its reason, a passing retry takes the row off, and a machine without a fleet store changes nothing",scratch(async directory=>{
 const root=join(directory,"checkout"),store=join(directory,"store"),cs=changeset(root,{"✏️s/base/src/lib.rs":"pub fn uno()->u32{1}\n"});
 mkdirSync(store,{recursive:true});await storeGateV1.settle(store);write(root,".cache/f/machine.json",JSON.stringify({version:1,originId:"g1-m09",groupId:"g1",storeRoot:store}));
 const failure={crate:"mid",role:"dependent" as const,via:["base"],error:{code:"E0425",message:"cannot find function `one`",file:"✏️s/mid/src/lib.rs",line:2}};
 const failed={status:"failed" as const,touched:["base"],dependents:["mid"],failures:[failure],blocked:[],groups:[]};
 const row=rustRefusalRowV1({changeset:cs,verdict:failed,author:"g1-m09",nowMs:7});
 expect(row).toMatchObject({id:"H177:stage",kind:"refused",author:"g1-m09",lane:"H177",crate:"base",atMs:7,files:["✏️s/base/src/lib.rs"],failures:[failure]});
 rustPublishOutcomeV1({root,environment:{},changeset:cs,verdict:failed,nowMs:7});
 const records=rustHeldReadV1(store,8);
 expect(records.length).toBe(1);expect(records[0]!.origin).toBe("g1-m09");expect(records[0]!.rows[0]!.failures[0]!.crate).toBe("mid");
 rustPublishOutcomeV1({root,environment:{},changeset:cs,verdict:{...failed,status:"unverified",reason:"600 crates > 400",failures:[]},nowMs:9});
 expect(rustHeldReadV1(store,10)[0]!.rows.map(item=>[item.id,item.reason])).toEqual([["H177:stage","600 crates > 400"]]);
 rustPublishOutcomeV1({root,environment:{},changeset:cs,verdict:{...failed,status:"passed",failures:[]},nowMs:11});
 expect(rustHeldReadV1(store,12)).toEqual([]);
 expect(existsSync(join(store,"v1","origins","g1-m09","held.json"))).toBe(false);
 rustPublishOutcomeV1({root:join(directory,"nowhere"),environment:{},changeset:cs,verdict:failed,nowMs:13});
 expect(rustHeldReadV1(store,14)).toEqual([]);
}));

test("a dependent the fleet board already lists as broken with the same error does not fail the landing, and a machine without a fleet store knows nothing",scratch(async directory=>{
 const live=workspace(directory,"live"),edit=edits.find(row=>row.id==="rename")!.files,overlay=workspace(directory,"overlay",edit),store=join(directory,"store");
 mkdirSync(store,{recursive:true});await storeGateV1.settle(store);write(live,".cache/f/machine.json",JSON.stringify({version:1,originId:"g1-m01",groupId:"g1",storeRoot:store}));
 const error={code:"E0425",message:"cannot find function `one` in crate `base`",file:"✏️s/mid/src/lib.rs",line:2};
 brokenWriteBoardV1(store,{version:1,origin:"g1-m01",atMs:5,cursor:{},dirty:{},rows:[{crate:"mid",status:"broken",firstError:error,checkedAtMs:5,brokenSinceMs:1},{crate:"top",status:"ok",checkedAtMs:5}]});
 expect([...(await rustKnownBrokenV1(live,{},10)).keys()]).toEqual(["mid"]);
 expect((await rustKnownBrokenV1(join(directory,"nowhere"),{},10)).size).toBe(0);
 const result=await rustGateV1({root:live,overlay,changeset:changeset(live,edit),language:"en"},{fleet:fakeFleet(request=>done(request,Object.fromEntries(request.group.crates.filter(crate=>crate==="mid").map(crate=>[crate,error] as const)))),now:()=>10,environment:{}});
 expect(result.passed).toBe(true);expect(result.verdict.failures.map(row=>[row.crate,row.preexisting])).toEqual([["mid",true]]);
 expect(result.lines.join("\n")).toContain("already broken before this change");
}));

test("the fleet port ships the delta by digest with the gate kind cargo and the crate names, answers what the worker found, and is unavailable when disabled, for suites, when no worker takes it and on a fault",scratch(async directory=>{
 const live=workspace(directory,"live"),edit=edits.find(row=>row.id==="rename")!.files,graph=rustGraphV1(live),cs=changeset(live,edit),seen:{file:string;gate:unknown;digests:string[];budget:number}[]=[];
 const group={id:0,crates:["base","mid"],jobs:4,workspace:"✏️s/Cargo.toml"},request=(phase:"check"|"suites"):RustFleetRequestV1=>({group,phase,changeset:cs,language:"en"});
 const answer={kind:"done" as const,origin:"g1-m03",result:{errors:{mid:{code:"E0425",message:"x"}},built:["base"],tail:"t",exitCode:101},exitCode:101,stderr:"",streamed:false,seconds:2.5};
 const needs:(number|undefined)[]=[],offload=((input:{file:string;needMegabytes?:number;overlay:{value:{gate:unknown};bytes:ReadonlyMap<string,Uint8Array>};budgetSeconds:number})=>{needs.push(input.needMegabytes);seen.push({file:input.file,gate:input.overlay.value.gate,digests:[...input.overlay.bytes.keys()],budget:input.budgetSeconds});return Promise.resolve(answer);}) as never;
 const port=rustFleetPortV1(live,{},graph,{offload});
 expect(await port(request("check"))).toEqual({kind:"done",worker:"g1-m03",seconds:2.5,exitCode:101,errors:{mid:{code:"E0425",message:"x"}},built:["base"],tail:"t"});
 expect(seen).toEqual([{file:"✏️s/base/Cargo.toml",gate:{kind:"cargo",paths:["✏️s/base/Cargo.toml","✏️s/mid/Cargo.toml"]},digests:cs.entries.map(row=>row.after!),budget:policy.gate.budgetSeconds}]);
 expect(needs).toEqual([policy.gate.memory.offloadJobs*policy.gate.memory.ceilingMegabytes]);expect(group.jobs*policy.gate.memory.ceilingMegabytes).toBeGreaterThan(needs[0]!);
 expect((await rustFleetPortV1(live,{SEMIO_LAND_RUST_REMOTE:"never"},graph,{offload})(request("check"))).kind).toBe("unavailable");
 expect(await rustFleetPortV1(live,{},graph,{offload})(request("suites"))).toMatchObject({kind:"unavailable",reason:"phase"});
 expect(await rustFleetPortV1(live,{},graph,{offload:(()=>Promise.resolve({kind:"local",reason:"no-idle-machine",detail:"none"})) as never})(request("check"))).toEqual({kind:"unavailable",reason:"no-idle-machine",detail:"none"});
 expect(await rustFleetPortV1(live,{},graph,{offload:(()=>Promise.reject(Error("boom"))) as never})(request("check"))).toEqual({kind:"unavailable",reason:"fault",detail:"boom"});
 expect(await rustFleetPortV1(live,{},graph,{offload:(()=>Promise.resolve({kind:"unmet",origin:"w",unmet:"memory",detail:"no headroom"})) as never})(request("check"))).toEqual({kind:"unavailable",reason:"unmet",detail:"no headroom"});
}));

const store=(root:string,rows:Readonly<Record<string,string>>)=>{for(const [name,digest] of Object.entries(rows))write(root,[...policy.gate.door.store,name,policy.gate.door.pointer].join("/"),JSON.stringify({version:1,entry:"e",digest}));};

test("the live door is chosen when the checkout holds a sealed implementation, names the digests it runs, and the overlay door is the cold fallback; the arguments name the overlay workspace by an absolute manifest path (an independent Python reading agrees)",scratch(directory=>{
 const live=join(directory,"live"),overlay=join(directory,"overlay");mkdirSync(live,{recursive:true});mkdirSync(overlay,{recursive:true});
 expect(rustDoorV1({root:live,overlay},{})).toEqual({kind:"overlay",cwd:overlay,root:overlay,identity:""});
 store(live,{b2:"b".repeat(64),a1:"a".repeat(64)});
 const door=rustDoorV1({root:live,overlay},{});
 expect(door).toEqual({kind:"live",cwd:live,root:live,identity:"aaaaaaaaaaaa,bbbbbbbbbbbb"});
 expect(rustDoorV1({root:live,overlay},{[policy.gate.door.variable]:"overlay"}).kind).toBe("overlay");
 expect(rustDoorV1({root:live,overlay:live},{}).kind).toBe("overlay");
 const root={id:0,crates:["base","mid"],jobs:3,workspace:"Cargo.toml"},nested={id:1,crates:["leaf"],jobs:2,workspace:"✏️s/🔌️plugins/Cargo.toml"};
 const rooted=rustDoorArgumentsV1(root,"check",overlay),inner=rustDoorArgumentsV1(nested,"check",overlay);
 expect(rooted.slice(rooted.indexOf("--manifest-path"),rooted.indexOf("--manifest-path")+2)).toEqual(["--manifest-path",join(overlay,"Cargo.toml")]);
 expect(rooted.indexOf("--manifest-path")).toBeLessThan(rooted.indexOf("--jobs"));expect(rooted.slice(-4)).toEqual(["-p","base","-p","mid"]);
 expect(inner[inner.indexOf("--manifest-path")+1]).toBe(join(overlay,"✏️s/🔌️plugins/Cargo.toml"));expect(inner.filter(argument=>argument==="--manifest-path").length).toBe(1);
 const python3=spawnSync("python3",["-I","-c","import json,os,sys\nov=sys.argv[1]\nrows=json.loads(sys.argv[2])\nout=[]\nfor r in rows:\n i=r.index('--manifest-path')\n out.append(os.path.isabs(r[i+1]) and os.path.commonpath([ov,r[i+1]])==ov and r.index('--jobs')>i)\nprint(json.dumps(out))",overlay,JSON.stringify([rooted,inner])],{encoding:"utf8"});
 expect(python3.status).toBe(0);expect(JSON.parse(python3.stdout)).toEqual([true,true]);
}));

test("the local run starts the repo tool from the live door in the checkout over the overlay manifest, speaks English, and a real child that reports 1 of 10 cores is ended at once (its whole process group) when the answer is hold, but runs on when the answer is go",scratch(async directory=>{
 if(process.platform==="win32")return;
 const live=workspace(directory,"live"),overlay=workspace(directory,"overlay",edits[0]!.files);store(live,{one:"c".repeat(64)});
 const record=join(directory,"record.json"),pids=join(directory,"pids");
 write(directory,"fake-repo.sh",`#!/bin/sh\nprintf '{"cwd":"%s","root":"%s","language":"%s","args":"%s"}' "$(pwd -P)" "$SEMIO_WORKSPACE_ROOT" "$SEMIO_LANGUAGE" "$*" > '${record}'\necho $$ > '${pids}'\nsleep 40 &\necho $! >> '${pids}'\necho '[capacity] admitted cargo with 1 of 10 job(s): the host cannot carry more right now' >&2\nif [ -n "$FAKE_FINISH" ]; then kill $!; exit 0; fi\nwait\n`);
 const script=join(directory,"fake-repo.sh");spawnSync("chmod",["+x",script]);
 const before=process.env[policy.gate.binaryVariable];process.env[policy.gate.binaryVariable]=script;
 try{
  const group={id:0,crates:["base"],jobs:2,workspace:"Cargo.toml"},seen:{jobs:number;planned:number}[]=[],began=Date.now();
  const held=await rustSpawnV1({root:realpathSync(live),overlay:realpathSync(overlay),group,phase:"check",admitted:row=>{seen.push(row);return false;}});
  expect(Date.now()-began).toBeLessThan(15000);expect(seen).toEqual([{jobs:1,planned:10}]);expect(held.exitCode).not.toBe(0);
  const row=JSON.parse(readFileSync(record,"utf8")) as {cwd:string;root:string;language:string;args:string};
  expect(row.cwd).toBe(realpathSync(live));expect(row.root).toBe(realpathSync(live));expect(row.language).toBe("en");
  expect(row.args).toContain("--manifest-path "+realpathSync(overlay)+"/Cargo.toml");expect(row.args).toContain("-p base");
  for(const pid of readFileSync(pids,"utf8").trim().split("\n").map(Number)){for(const until=Date.now()+10000;Date.now()<until;await new Promise(done=>setTimeout(done,50))){try{process.kill(pid,0);}catch{break;}}expect(()=>process.kill(pid,0)).toThrow();}
  process.env.FAKE_FINISH="1";
  const go=await rustSpawnV1({root:live,overlay,group,phase:"check",admitted:()=>true});
  expect(go.exitCode).toBe(0);expect(go.output).toContain("admitted cargo with 1 of 10");
  const overlayRun=await rustSpawnV1({root:live,overlay,group,phase:"check",door:{kind:"overlay",cwd:overlay,root:overlay,identity:""}});
  expect(JSON.parse(readFileSync(record,"utf8")).root).toBe(realpathSync(overlay));
  expect(overlayRun.exitCode).toBe(0);
 }finally{delete process.env.FAKE_FINISH;if(before===undefined)delete process.env[policy.gate.binaryVariable];else process.env[policy.gate.binaryVariable]=before;}
}));

test("a long cargo is never started on a sliver of the machine: the run is held and queued again while the planned units at the admitted cores exceed the bound (decisions equal an independent Python table), goes on at enough cores, after the wait budget, without a measured hint or when everything planned was admitted, and the gate says so in both languages",async()=>{
 const group={id:0,crates:["base"],jobs:2,workspace:"Cargo.toml"},base={root:"/r",overlay:"/o",group,phase:"check" as const},rule=policy.gate.cores;
 const cases=[[300,1,10],[300,2,10],[300,4,10],[300,10,10],[120,1,10],[1000,3,3],[1000,1,1],[5000,8,10],[150,1,2]] as const;
 const python3=spawnSync("python3",["-I","-c","import json,math,sys\nrule=json.loads(sys.argv[1])\nprint(json.dumps([[u,j,p,not(j>=p or math.ceil(u*rule['secondsPerUnit']/max(1,j))<=rule['maximumSeconds']),math.ceil(u*rule['secondsPerUnit']/max(1,j))] for u,j,p in json.loads(sys.argv[2])]))",JSON.stringify(rule),JSON.stringify(cases)],{encoding:"utf8"});
 expect(python3.status).toBe(0);
 for(const [units,jobs,planned,hold,expected] of JSON.parse(python3.stdout) as [number,number,number,boolean,number][]){
  let attempt=0,clock=0;const holding:{expected:number;jobs:number}[]=[],pauses:number[]=[];
  const inner=async(request:Parameters<ReturnType<typeof rustLocalCoresV1>>[0])=>{attempt++;const go=request.admitted!(attempt===1?{jobs,planned}:{jobs:planned,planned});return {exitCode:go?0:1,output:go?"ok":"",...go?{}:{signal:"SIGTERM"}};};
  const run=await rustLocalCoresV1(inner,{units:()=>units,now:()=>clock,sleep:async milliseconds=>{pauses.push(milliseconds);clock+=milliseconds;}})({...base,holding:row=>holding.push({expected:row.expected,jobs:row.jobs})});
  expect(run.exitCode,JSON.stringify([units,jobs,planned])).toBe(0);expect(attempt).toBe(hold?2:1);expect(holding).toEqual(hold?[{expected,jobs}]:[]);expect(pauses).toEqual(hold?[rule.pollMilliseconds]:[]);
 }
 let attempt=0,clock=0;const pauses:number[]=[];
 const stubborn=async(request:Parameters<ReturnType<typeof rustLocalCoresV1>>[0])=>{attempt++;const go=request.admitted!({jobs:1,planned:10});return {exitCode:go?0:1,output:""};};
 const final=await rustLocalCoresV1(stubborn,{units:()=>400,now:()=>clock,sleep:async milliseconds=>{pauses.push(milliseconds);clock+=milliseconds;}})(base);
 expect(final.exitCode).toBe(0);expect(attempt).toBe(Math.ceil(rule.waitMilliseconds/rule.pollMilliseconds)+1);expect(pauses.reduce((sum,value)=>sum+value,0)).toBe(rule.waitMilliseconds);
 let calls=0;
 expect((await rustLocalCoresV1(async request=>{calls++;return {exitCode:request.admitted!({jobs:1,planned:10})?0:1,output:""};},{units:()=>undefined,sleep:async()=>{}})(base)).exitCode).toBe(0);expect(calls).toBe(1);
 const control=new AbortController();let cancelled=0;
 await expect(rustLocalCoresV1(async request=>{cancelled++;control.abort();request.admitted!({jobs:1,planned:10});return {exitCode:1,output:""};},{units:()=>900,sleep:async()=>{}})({...base,signal:control.signal})).rejects.toThrow("cancelled");expect(cancelled).toBe(1);
});

test("the gate tells which door ran the local group and why it queued again, in English and German",scratch(async directory=>{
 const live=workspace(directory,"live"),bodyEdit=edits[0]!.files,overlay=workspace(directory,"overlay",bodyEdit);store(live,{one:"d".repeat(64)});
 const ok=JSON.stringify({reason:"compiler-artifact",package_id:"path+file:///x/base#0.1.0"})+"\n";
 for(const language of ["en","de"] as const){
  const notices:string[]=[],doors:string[]=[];
  const result=await rustGateV1({root:live,overlay,changeset:changeset(live,bodyEdit),language},{fleet:async()=>({kind:"unavailable",reason:"no-idle-machine",detail:"busy"}),local:async request=>{doors.push(request.door!.kind+":"+request.door!.identity);request.holding?.({jobs:1,planned:10,units:300,expected:1500,seconds:5});return {exitCode:0,output:ok};},notice:line=>notices.push(line),environment:{}});
  expect(result.passed).toBe(true);expect(doors).toEqual(["live:dddddddddddd"]);
  const all=notices.join("\n");
  expect(all).toContain("dddddddddddd");expect(all).toContain(live);expect(all).toContain(overlay);expect(all).toContain(language==="en"?"queues again for more cores":"stellt sich für mehr Kerne erneut an");
  expect(all).toContain("1 "+(language==="en"?"of":"von")+" 10");expect(all).not.toContain("{");
 }
 const forced:string[]=[];
 await rustGateV1({root:live,overlay,changeset:changeset(live,bodyEdit),language:"en"},{fleet:async()=>({kind:"unavailable",reason:"x",detail:""}),local:async request=>{forced.push(request.door!.kind);return {exitCode:0,output:ok};},environment:{[policy.gate.door.variable]:"overlay"}});
 expect(forced).toEqual(["overlay"]);
}));
