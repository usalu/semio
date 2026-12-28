import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative} from "node:path";
import {STAGE_RUN_PROTOCOL_V1} from "../../🟦️.ts";
import {runStageCliV1,stageArgumentsV1} from "../../⌨️command/🟦️.ts";
import {stageRunTextV1} from "../../📖️texts/🟦️.ts";
import {landChangesetV1,landCheckoutV1,landDeleteV1,readLandPolicyV1} from "../../../🟦️.ts";
import {lockCheckV1} from "../../../../🚧️limits/🔒️lock/🟦️.ts";
import {stageLockMembersV1} from "../🫧️owners/🟦️.ts";
import {stageLockPlanV1,stageLockV1,type StageLockPortsV1} from "../🟦️.ts";
import type {StageCargoRunV1} from "../../🦀️cargo/🟦️.ts";
import {pinnedRustToolchainV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/📌️pinned/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import membership from "./members.json" with {type:"json"};
import planning from "./plan.json" with {type:"json"};

type Row=Readonly<{name:string;stage:Readonly<Record<string,string|null>>;workspaces:readonly string[];removed:readonly string[];staged:readonly string[];note:string}>;
const rows=fixture.cases as unknown as readonly Row[],rename=rows[0]!,oracle=join(import.meta.dir,"🐍️.py");
const toml=(text:string):{package:readonly {name:string;version:string;dependencies?:readonly string[]}[]}=>(globalThis as unknown as {Bun:{TOML:{parse:(text:string)=>never}}}).Bun.TOML.parse(text);
const plain={...Object.fromEntries(Object.entries(process.env).filter(([name])=>!/^(RUSTC|RUSTFLAGS|CARGO_BUILD_|CARGO_ENCODED_|CARGO_TARGET_DIR)/u.test(name))),CARGO_BUILD_RUSTC:"rustc",CARGO_BUILD_RUSTC_WRAPPER:""};
const cargoBinary=process.env.SEMIO_TOOL_CARGO??"cargo";
const environment:NodeJS.ProcessEnv={...plain,...pinnedRustToolchainV1().environment};
const packages=(text:string):readonly string[]=>toml(text).package.map(row=>JSON.stringify([row.name,row.version,(row.dependencies??[]).map(entry=>entry.split(" ")[0]!).sort()])).sort();
const memberPackage=(name:string,version="0.1.0")=>`[package]\nname="${name}"\nversion="${version}"\nedition="2021"\n[lib]\npath="lib.rs"\n`;
const expected=(row:Row):Readonly<Record<string,readonly string[]>>=>{
 const run=spawnSync("python3",["-I",oracle,join(import.meta.dir,"🔣️.json"),row.name],{encoding:"utf8",env:environment,cwd:tmpdir()});
 expect(run.status,run.stderr).toBe(0);
 return Object.fromEntries(Object.entries(JSON.parse(run.stdout) as Record<string,unknown[]>).map(([path,list])=>[path,list.map(item=>JSON.stringify(item)).sort()]));
};
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const scratch=(body:(directory:string)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"stage-lock-"));try{await body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const cargo=async(run:StageCargoRunV1)=>{expect(run.store).toBe(fixture.lockStore);const out=spawnSync(cargoBinary,[...run.arguments],{cwd:run.overlay,encoding:"utf8",env:environment});return {status:out.status,output:out.stdout+out.stderr};};

const world=(directory:string,row:Row,seams:Partial<StageLockPortsV1>={})=>{
 const live=join(directory,"live"),stage=join(directory,"stage"),lines:string[]=[];
 for(const [path,text] of Object.entries(fixture.live))put(live,path,text);
 mkdirSync(join(live,".cache"),{recursive:true});
 for(const [path,text] of Object.entries(row.stage)){
  if(text===null)landDeleteV1(live,stage,[path],live);
  else{landCheckoutV1(live,stage,[path],{lane:"T1",title:"t"},live);put(stage,"tree/"+path,text);}
 }
 const build=async(_root:string,overlay:string)=>{mkdirSync(join(overlay,"✏️s"),{recursive:true});writeFileSync(join(overlay,".land-overlay"),"1\n");};
 const run:StageLockPortsV1={rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"base"),policy:readLandPolicyV1(),build:build as never,cargo,...seams};
 const request={root:live,directory:stage,files:[] as string[],language:"en" as const,environment:process.env,notice:(line:string)=>lines.push(line)};
 return {live,stage,lines,run,request};
};
const entries=(stage:string)=>Object.fromEntries(landChangesetV1(stage).entries.map(entry=>[entry.path,entry.op]));

test("every case of the table stages exactly its locks, and each regenerated lock holds the package set that cargo itself resolves on an independent copy (fixture, language-agnostic)",async()=>{
 for(const row of rows)await scratch(async directory=>{
  const {live,stage,lines,run,request}=world(directory,row);
  const result=await stageLockV1(request,run);
  expect(result.status,row.name+"\n"+result.lines.join("\n")).toBe("passed");
  expect(result.command).toBe("lock");
  const locks=Object.entries(entries(stage)).filter(([path])=>path.endsWith("Cargo.lock")).map(([path,op])=>path+":"+op).sort();
  expect(locks,row.name).toEqual([...row.staged.map(path=>path+":"+(row.removed.includes(path)?"delete":"write"))].sort());
  const oracleSets=expected(row);
  for(const path of Object.keys(oracleSets))expect(packages(readFileSync(join(stage,"tree",path),"utf8")),row.name+" "+path).toEqual(oracleSets[path]!);
  expect(Object.keys(oracleSets).sort(),row.name).toEqual(row.workspaces.map(workspace=>workspace+"/Cargo.lock").sort());
  for(const path of row.workspaces)expect(readFileSync(join(live,path,"Cargo.lock"),"utf8")).toBe((fixture.live as Record<string,string>)[path+"/Cargo.lock"]!);
  if(row.note==="affected"){
   expect(lines.some(line=>line.includes("(1/2)"))).toBe(true);expect(lines.some(line=>line.includes("(2/2)"))).toBe(true);
   expect(lines.some(line=>line.includes("2 of 3 Cargo workspace(s)"))).toBe(true);
   expect(lockCheckV1(result.overlay,row.workspaces.flatMap(workspace=>[workspace+"/Cargo.toml",...(workspace.endsWith("/ws")?["core","util","app"].map(member=>workspace+"/"+member+"/Cargo.toml"):[])]))).toEqual([]);
  }
  if(row.note==="none")expect(result.lines).toEqual([stageRunTextV1("en","none.lock")]);
 })();
});

test("without the staged locks the renamed manifests do not resolve against the live locks, so the operation fixes a real finding",scratch(async directory=>{
 const tree=join(directory,"tree");
 for(const [path,text] of Object.entries({...fixture.live,...rename.stage}))put(tree,path,text as string);
 const findings=lockCheckV1(tree,["✏️s/ws/util/Cargo.toml","✏️s/ws/app/Cargo.toml","✏️s/other/Cargo.toml"]);
 expect(findings.length).toBeGreaterThan(0);
}));

test("with stale every lock that fails the lock check is regenerated as cargo resolves it, without a staged manifest, and the live tree stays (fixture, language-agnostic)",scratch(async directory=>{
 const row=fixture.stale[0]!,{live,stage,lines,run,request}=world(directory,rows[2]!);
 for(const [path,text] of Object.entries(row.locks))put(live,path,text);
 expect((await stageLockV1(request,run)).lines).toEqual([stageRunTextV1("en","none.lock")]);
 const result=await stageLockV1({...request,stale:true},run);
 expect(result.status,result.lines.join("\n")).toBe("passed");
 expect(Object.keys(entries(stage)).filter(path=>path.endsWith("Cargo.lock")).sort()).toEqual(row.workspaces.map(workspace=>workspace+"/Cargo.lock").sort());
 for(const [path,list] of Object.entries(expected(row as never)))expect(packages(readFileSync(join(stage,"tree",path),"utf8"))).toEqual(list);
 expect(lines).toContain(stageRunTextV1("en","progress.lock.failing",{count:2,total:3}));
 for(const [path,text] of Object.entries(row.locks))expect(readFileSync(join(live,path),"utf8")).toBe(text);
}));

test("with stale a lock that cannot be regenerated is named and fails the run, while every other lock is staged as cargo resolves it",scratch(async directory=>{
 const row=fixture.stale[0]!,broken=[...row.workspaces].sort()[0]!,rest=row.workspaces.filter(workspace=>workspace!==broken);
 const {live,stage,lines,run,request}=world(directory,rows[2]!,{cargo:async call=>call.arguments.some(argument=>argument===broken+"/Cargo.toml")?{status:101,output:"error: no matching package\n"}:await cargo(call)});
 for(const [path,text] of Object.entries(row.locks))put(live,path,text);
 const result=await stageLockV1({...request,stale:true},run),failure=result.lines[result.lines.length-1]!;
 expect(result.status).toBe("failed");expect(failure).toContain(broken);expect(failure).toContain("no matching package");expect(lines).toContain(failure);
 expect(rest.length).toBeGreaterThan(0);
 expect(Object.keys(entries(stage)).filter(path=>path.endsWith("Cargo.lock")).sort()).toEqual(rest.map(workspace=>workspace+"/Cargo.lock").sort());
 const oracleSets=expected(row as never);
 for(const workspace of rest)expect(packages(readFileSync(join(stage,"tree",workspace+"/Cargo.lock"),"utf8"))).toEqual(oracleSets[workspace+"/Cargo.lock"]!);
}));

test("with stale a tree of resolving locks regenerates nothing, a cancelled check stops before cargo, and only lock takes the flag",scratch(async directory=>{
 let calls=0;
 const {stage,live,request,run}=world(directory,rows[2]!,{cargo:async()=>{calls++;return {status:0,output:""};}}),errors:string[]=[];
 expect((await stageLockV1({...request,stale:true},run)).lines).toEqual([stageRunTextV1("en","none.stale")]);
 const stop=new AbortController();
 expect((await stageLockV1({...request,stale:true,signal:stop.signal,notice:line=>{if(line===stageRunTextV1("en","progress.lock.check",{total:3}))stop.abort();}},run)).status).toBe("cancelled");
 expect(calls).toBe(0);
 expect(await runStageCliV1(live,["typecheck",stage,"--stale","--language","de"],{},()=>{},{notice:line=>errors.push(line),run})).toBe(2);
 expect(errors[errors.length-1]).toContain("--stale");
}));

test("an inline and a separate language option read the same",()=>{
 for(const language of ["en","de"])for(const args of [["--language="+language],["--language",language]])expect<string|undefined>(stageArgumentsV1(["lock","s",...args]).language).toBe(language);
});

test("a cancelled run stops during the calls, names cancelled and stages nothing",scratch(async directory=>{
 const stop=new AbortController();let calls=0;
 const {stage,request,run}=world(directory,rename,{cargo:async()=>{calls++;stop.abort();throw new Error("aborted");}});
 const result=await stageLockV1({...request,signal:stop.signal},run);
 expect(result.status).toBe("cancelled");expect(calls).toBe(1);
 expect(Object.keys(entries(stage)).filter(path=>path.endsWith("Cargo.lock"))).toEqual([]);
}));

test("a failing cargo call is a failed verdict that names the workspace and its output and stages nothing",scratch(async directory=>{
 const {stage,request,run}=world(directory,rename,{cargo:async()=>({status:101,output:"error: no matching package\n"})});
 const result=await stageLockV1(request,run);
 expect(result.status).toBe("failed");expect(result.lines[0]).toContain("✏️s/other");expect(result.lines[0]).toContain("no matching package");
 expect(Object.keys(entries(stage)).filter(path=>path.endsWith("Cargo.lock"))).toEqual([]);
}));

test("a lock that still does not resolve its manifests fails the verdict with the finding in both languages",scratch(async directory=>{
 const {stage,request,run}=world(directory,rename,{cargo:async()=>({status:0,output:""})});
 const result=await stageLockV1(request,run);
 expect(result.status).toBe("failed");expect(result.lines.length).toBeGreaterThan(0);
 expect(stageRunTextV1("de","lock.unresolved",{file:"a",item:"b",code:"c"})).toContain("nicht durch die Cargo.lock aufgelöst");
 expect(Object.keys(entries(stage)).filter(path=>path.endsWith("Cargo.lock"))).toEqual([]);
}));

test("the command runs lock with the stage argument, prints JSON in the chosen language and refuses file arguments",scratch(async directory=>{
 const {stage,live,run}=world(directory,rows[2]!),out:string[]=[],errors:string[]=[];
 expect(await runStageCliV1(live,["lock",stage,"--json","--language","de"],{},line=>out.push(line),{notice:line=>errors.push(line),run})).toBe(0);
 const printed=JSON.parse(out.join("\n")) as {command:string;status:string;lines:string[]};
 expect(printed.command).toBe("lock");expect(printed.status).toBe("passed");expect(printed.lines).toEqual([stageRunTextV1("de","none.lock")]);
 expect(await runStageCliV1(live,["lock",stage,"--","a.ts","--language","en"],{},line=>out.push(line),{notice:line=>errors.push(line),run})).toBe(2);
 expect(errors[errors.length-1]).toContain("takes no files");
}));

test("members follow the globs and excludes of the workspace, and the plan names workspaces by the changed and the deleted manifests",scratch(async directory=>{
 put(directory,"w/Cargo.toml",'[workspace]\nmembers=["c/*"]\nexclude=["c/skip"]\n');
 for(const name of ["a","b","skip"])put(directory,"w/c/"+name+"/Cargo.toml","[package]\n");
 expect(stageLockMembersV1(directory,"w",toml('[workspace]\nmembers=["c/*"]\nexclude=["c/skip"]\n') as never)).toEqual(["w/c/a/Cargo.toml","w/c/b/Cargo.toml"]);
 const one={inputs:new Set(["x/Cargo.toml","y/Cargo.toml"])},two={inputs:new Set(["z/Cargo.toml"])},gone={inputs:new Set(["g/Cargo.toml"])};
 const plan=stageLockPlanV1(new Map([["x",one],["z",two]]),new Map([["x",one],["g",gone],["z",two]]),["y/Cargo.toml"],["g/Cargo.toml"],path=>path==="z/Cargo.toml");
 expect(plan).toEqual({regenerate:["x"],remove:["g"],total:3});
}));

test("the Stage lock planner follows the shared live and overlay custody vectors",()=>{
 const entries=(rows:Readonly<Record<string,readonly string[]|undefined>>)=>new Map(Object.entries(rows).map(([root,paths])=>[root,{inputs:new Set(paths??[])}]));
 for(const row of planning.cases){
  expect(stageLockPlanV1(entries(row.overlay),entries(row.live),row.changed,row.deleted,path=>row.existing.includes(path)),row.name).toEqual(row.plan);
 }
});

for(const fixture of membership.cases)test(fixture.name,scratch(async directory=>{
 for(const [index,path] of membership.directories.entries()){
  put(directory,path+"/Cargo.toml",memberPackage("stage_member_"+index));
  put(directory,path+"/lib.rs","");
 }
 const manifest=`[workspace]\nresolver="2"\nmembers=${JSON.stringify(fixture.members)}\nexclude=${JSON.stringify(fixture.exclude)}\n`+(fixture.rootPackage?memberPackage("stage_workspace"):"");
 put(directory,"Cargo.toml",manifest);
 if(fixture.rootPackage)put(directory,"lib.rs","");
 const report=spawnSync(cargoBinary,["metadata","--no-deps","--offline","--format-version=1"],{cwd:directory,encoding:"utf8",env:environment,timeout:10000});
 expect(report.status,report.stderr).toBe(0);
 const memberManifests=(JSON.parse(report.stdout).packages as {manifest_path:string}[]).map(row=>row.manifest_path);
 const expected=fixture.expected.map(path=>path==="."?"Cargo.toml":path+"/Cargo.toml").sort();
 const observedRoot=realpathSync(directory);
 expect(memberManifests.map(path=>relative(observedRoot,path).replaceAll("\\","/")).sort()).toEqual(expected);
 expect(stageLockMembersV1(directory,".",toml(manifest) as never)).toEqual(expected);
 const inventory=["Cargo.toml",...membership.directories.map(path=>path+"/Cargo.toml")];
 expect(stageLockMembersV1(directory,".",toml(manifest) as never,inventory)).toEqual(expected);
}));

test("editing a wildcard member regenerates its real Cargo.lock under the ordinary stage lock implementation",scratch(async directory=>{
 const {workspace,member,before,after}=membership.regeneration;
 const live=join(directory,"live"),stage=join(directory,"stage");
 const directoryOfMember=workspace+"/"+member,changed=directoryOfMember+"/Cargo.toml",lock=workspace+"/Cargo.lock";
 put(live,workspace+"/Cargo.toml",'[workspace]\nresolver="2"\nmembers=["crates/foo-*"]\nexclude=["crates/foo-skip"]\n');
 put(live,changed,memberPackage("kept",before));put(live,directoryOfMember+"/lib.rs","");
 put(live,workspace+"/crates/foo-skip/Cargo.toml",memberPackage("excluded"));put(live,workspace+"/crates/foo-skip/lib.rs","");
 const first=spawnSync(cargoBinary,["generate-lockfile","--offline"],{cwd:join(live,workspace),encoding:"utf8",env:environment,timeout:10000});
 expect(first.status,first.stderr).toBe(0);
 const original=readFileSync(join(live,lock),"utf8");
 mkdirSync(join(live,".cache"),{recursive:true});
 landCheckoutV1(live,stage,[changed],{lane:"T1",title:"Wildcard member"},live);
 put(stage,"tree/"+changed,memberPackage("kept",after));
 const build=async(_root:string,overlay:string)=>{mkdirSync(join(overlay,"✏️s"),{recursive:true});writeFileSync(join(overlay,".land-overlay"),"1\n");};
 const result=await stageLockV1({root:live,directory:stage,files:[],language:"en",environment}, {
  rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"base"),policy:readLandPolicyV1(),build:build as never,cargo,
 });
 expect(result.status,result.lines.join("\n")).toBe("passed");
 expect(entries(stage)[lock]).toBe("write");
 expect(packages(readFileSync(join(stage,"tree",lock),"utf8"))).toEqual([JSON.stringify(["kept",after,[]])]);
 expect(readFileSync(join(live,lock),"utf8")).toBe(original);
}));
