/** 🧹️ Contract: the build-output collector removes only what the replica never shares, git never tracks, nothing holds and nothing wrote for the declared age; the vectors of the JSON fixture are language-agnostic and git (`check-ignore`, `ls-files`) is the third-party check of the ignore and tracked answers.
 * @see ../🟨️.mjs */
import{afterEach,expect,test}from"bun:test";
import{spawn,spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,renameSync,rmSync,symlinkSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join,sep}from"node:path";
import{buildOutputsCollectV1,buildOutputsDiscoverV1,buildOutputsGitIgnoredV1,buildOutputsGitTrackedV1,buildOutputsHoldersV1,buildOutputsListV1,buildOutputsPortsV1,buildOutputsTryRemoveV1}from"../🟨️.mjs";
import{meshCollectV1,meshDiskCensusV1,meshOutputImagePortsV1,meshPolicyV1,meshSchemaV1}from"../../🟨️.mjs";
import{compileJsonSchemaSubset}from"../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{compileIgnoreV1,sharedV1}from"../../../../../🚧️boundary/🟦️.ts";
import vectors from"./🧫️fixtures/🔣️.json"with{type:"json"};

/** 🧊️ No collect of this file reaches a command that deletes, ends or unmounts something on the machine it runs on: these ports stand in for `hdiutil detach`, `umount`, process signals, the process table and `tmutil`. */
const noRealCommands={detach:()=>false,emergency:{signal:()=>false,umount:()=>false,table:()=>null},reclaim:{dates:()=>[],thin:()=>({status:1,error:"no real command in a test"})},outputs:{release:()=>"no real command in a test"}};

const HOUR=3_600_000,GIB=2**30,scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"semio-outputs-"));scratch.push(path);return path;};
const policy={...meshPolicyV1.disk.buildOutputs,ageMilliseconds:vectors.policy.ageHours*HOUR,logBytes:vectors.policy.logBytes};
const validate=(definition:string,value:unknown)=>compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},meshSchemaV1).validate(value).length===0;

const build=(nowMs:number,files:readonly{path:string;bytes:number;ageHours:number}[]=vectors.files)=>{
 const root=temporary(),times=new Map<string,number>();
 for(const file of files){
  const path=join(root,...file.path.split("/"));mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"x".repeat(file.bytes));
  const at=nowMs-file.ageHours*HOUR;times.set(path,at);
  for(let parent=dirname(path);parent.length>root.length;parent=dirname(parent))times.set(parent,Math.max(times.get(parent)??0,at));
 }
 for(const [path,at] of times)utimesSync(path,new Date(at),new Date(at));
 writeFileSync(join(root,".gitignore"),vectors.gitignore);
 return root;
};
const tracked=new Set(vectors.tracked);
const fakePorts=(root:string,holders:Record<string,number[]>|null)=>{
 const ignore=compileIgnoreV1(vectors.gitignore);
 return{
  ignored:(rows:readonly{rel:string;kind:string}[])=>new Set(rows.filter(row=>!sharedV1(row.rel,row.kind==="directory",ignore)).map(row=>row.rel)),
  tracked:(rels:readonly string[])=>new Set(rels.filter(rel=>vectors.tracked.some(file=>file===rel||file.startsWith(`${rel}/`)))),
  open:(paths:readonly string[])=>holders===null?null:new Map(paths.map(path=>[path,holders[path.slice(root.length+1)]??[]] as [string,number[]])),
  remove:(path:string)=>rmSync(path,{recursive:true,force:true}),
 };
};
const holdersOf=(root:string)=>Object.fromEntries(Object.entries(vectors.held).map(([rel,pids])=>[rel,pids]));

test("every scenario of the vector gives its rows, exclusions and survivors",()=>{
 for(const scenario of vectors.scenarios){
  const now=Date.now(),root=build(now),ports=fakePorts(root,"holders" in scenario?scenario.holders as never:holdersOf(root));
  const found=buildOutputsListV1(root,policy,ports),expected=scenario.expected as Record<string,any>;
  if(expected.discovered!==undefined)expect(buildOutputsDiscoverV1(root,policy).rows.map(row=>row.rel).sort()).toEqual([...expected.discovered].sort());
  if(expected.excluded!==undefined)expect([...found.excluded].sort((a,b)=>a.rel<b.rel?-1:1).map(row=>({rel:row.rel,reason:row.reason}))).toEqual([...expected.excluded].sort((a:any,b:any)=>a.rel<b.rel?-1:1));
  const done=buildOutputsCollectV1(root,policy,now,ports,{eligible:found.rows,dryRun:scenario.dryRun});
  const byRel=new Map(done.rows.map(row=>[row.rel,row]));
  for(const row of expected.rows??[]){
   const got=byRel.get(row.rel);
   expect(got?.state,`${scenario.name}: ${row.rel}`).toBe(row.state);
   expect(got?.bytes).toBeGreaterThanOrEqual(row.minBytes);
   if(row.minFiles!==undefined)expect(got?.files).toBeGreaterThanOrEqual(row.minFiles);
   if(row.reason!==undefined)expect(got?.reason).toBe(row.reason);
   if(row.holders!==undefined)expect(got?.holders).toEqual(row.holders);
  }
  for(const [rel,state] of Object.entries(expected.states??{}))expect(byRel.get(rel)?.state,`${scenario.name}: ${rel}`).toBe(state);
  for(const [rel,reason] of Object.entries(expected.reasons??{}))expect(byRel.get(rel)?.reason,`${scenario.name}: ${rel}`).toBe(reason);
  for(const rel of expected.gone??[])expect(existsSync(join(root,...rel.split("/"))),`${scenario.name}: ${rel} is gone`).toBe(scenario.dryRun===true?true:false);
  for(const rel of expected.survivors??[])expect(existsSync(join(root,...rel.split("/"))),`${scenario.name}: ${rel} survives`).toBe(true);
  const removed=done.rows.filter(row=>row.state==="removed"||row.state==="would-remove");
  expect(done.bytes).toBe(removed.reduce((sum,row)=>sum+row.bytes,0));
 }
});

test("a mounted disk image is judged by its holders and released only below the floor; an unmounted one keeps the age rule",()=>{
 for(const scenario of vectors.images.scenarios){
  const now=Date.now(),root=build(now,[scenario.file]),holders=scenario.holders as Record<string,number[]>,base=fakePorts(root,holders);
  const ports={...base,attachment:()=>scenario.attachment as "attached"|"detached"|null,release:()=>scenario.release};
  const found=buildOutputsListV1(root,policy,ports);
  expect(found.rows.map(row=>[row.rel,row.kind]),scenario.name).toEqual([[scenario.file.path,"image"]]);
  const dry=buildOutputsCollectV1(root,policy,now,ports,{eligible:found.rows,dryRun:true,pressure:scenario.pressure}),real=buildOutputsCollectV1(root,policy,now,ports,{eligible:found.rows,pressure:scenario.pressure});
  expect(real.rows[0]!.state,scenario.name).toBe(scenario.expect.state);
  expect(dry.rows[0]!.state,scenario.name).toBe(scenario.expect.state==="removed"?"would-remove":"kept");
  if(scenario.expect.reason!==undefined)expect(real.rows[0]!.reason,scenario.name).toBe(scenario.expect.reason);
  expect(existsSync(join(root,...scenario.file.path.split("/"))),scenario.name).toBe(scenario.expect.state!=="removed");
 }
});

test("below the floor the oldest outputs beyond the budget go with only the budget age of quiet, above it the budget is not consulted",()=>{
 for(const scenario of vectors.budget.scenarios){
  const now=Date.now(),root=build(now,vectors.budget.files),ports=fakePorts(root,{}),budgeted={...policy,budgetBytes:vectors.budget.budgetBytes,budgetAgeMilliseconds:vectors.budget.budgetAgeHours*HOUR};
  const found=buildOutputsListV1(root,budgeted,ports),done=buildOutputsCollectV1(root,budgeted,now,ports,{eligible:found.rows,pressure:scenario.pressure}),byRel=new Map(done.rows.map(row=>[row.rel,row]));
  for(const [rel,state] of Object.entries(scenario.states))expect(byRel.get(rel)?.state,`${scenario.name}: ${rel}`).toBe(state);
  for(const [rel,reason] of Object.entries(scenario.reasons))expect(byRel.get(rel)?.reason,`${scenario.name}: ${rel}`).toBe(reason);
 }
});

/** ⏭️ Skipped: it runs the real `hdiutil` (create, attach, detach, forced detach) and kills a process; it has no port for them. */
test.skip("hdiutil, as the third-party check, agrees: a mounted image is attached, a busy volume keeps it, a free volume is detached and the image can go",()=>{
 const root=realpathSync(temporary()),image=join(root,"case.sparseimage"),mounts=join(root,"m"),hdiutil=(...args:string[])=>spawnSync("hdiutil",args,{encoding:"utf8"});
 mkdirSync(mounts);
 expect(hdiutil("create","-quiet","-type","SPARSE","-size","24m","-fs","APFS","-volname","semio-outputs-test",image).status).toBe(0);
 const attached=hdiutil("attach","-nobrowse","-noverify","-mountroot",mounts,image);
 try{
  expect(attached.status).toBe(0);
  const ports=meshOutputImagePortsV1(),volume=join(mounts,"semio-outputs-test");
  expect(ports.attachment(image)).toBe("attached");
  const busy=spawn("sleep",["60"],{cwd:volume,stdio:"ignore"});Bun.sleepSync(300);
  try{
   expect(ports.release(image,true)).toContain(String(busy.pid));
   expect(ports.release(image)).toContain(String(busy.pid));
   expect(ports.attachment(image)).toBe("attached");
  }finally{busy.kill("SIGKILL");Bun.sleepSync(500);}
  expect(ports.release(image,true)).toBeNull();expect(ports.attachment(image)).toBe("attached");
  expect(ports.release(image)).toBeNull();
  expect(ports.attachment(image)).toBe("detached");
  const found={rel:"case.sparseimage",kind:"image" as const,path:image,local:true},done=buildOutputsCollectV1(root,policy,Date.now(),{...buildOutputsPortsV1(root),...ports},{eligible:[found],pressure:true});
  expect(done.rows[0]!.state).toBe("kept");expect(done.rows[0]!.reason).toBe("young");
 }finally{spawnSync("hdiutil",["detach","-force",join(mounts,"semio-outputs-test")],{encoding:"utf8"});}
});

test("git, as the third-party check, answers the same ignore and tracked sets as the replica boundary on the vector tree",()=>{
 const now=Date.now(),root=build(now),git=(...args:string[])=>spawnSync("git",["-C",root,...args],{encoding:"utf8"});
 expect(git("init","-q").status).toBe(0);
 for(const rel of vectors.tracked)expect(git("add","-f","--",rel).status).toBe(0);
 const candidates=buildOutputsDiscoverV1(root,policy).rows,fake=fakePorts(root,{});
 const real=buildOutputsPortsV1(root);
 expect([...real.ignored(candidates)!].sort()).toEqual([...fake.ignored(candidates)].sort());
 expect([...real.tracked(candidates.map(row=>row.rel))!].sort()).toEqual([...fake.tracked(candidates.map(row=>row.rel))].sort());
 const found=buildOutputsListV1(root,policy,real);
 expect(found.unverified).toBe(false);
 expect(found.rows.map(row=>row.rel).sort()).toEqual(buildOutputsListV1(root,policy,fake).rows.map(row=>row.rel).sort());
});

test("only a pattern of the root gitignore counts: a nested ignore file or an info exclude keeps the path shared",()=>{
 const root=temporary(),git=(...args:string[])=>spawnSync("git",["-C",root,...args],{encoding:"utf8"});
 git("init","-q");writeFileSync(join(root,".gitignore"),"dist\n");
 mkdirSync(join(root,"a","dist"),{recursive:true});mkdirSync(join(root,"b","pkg"),{recursive:true});mkdirSync(join(root,"c","cargo-artifacts-1"),{recursive:true});
 writeFileSync(join(root,"b",".gitignore"),"pkg/\n");writeFileSync(join(root,".git","info","exclude"),"cargo-artifacts-*\n");
 expect([...buildOutputsGitIgnoredV1(root,["a/dist","b/pkg","c/cargo-artifacts-1"])!]).toEqual(["a/dist"]);
 expect(buildOutputsGitIgnoredV1(join(root,"missing"),["a/dist"])).toBeNull();
 expect(buildOutputsGitTrackedV1(join(root,"missing"),["a/dist"])).toBeNull();
});

test("the boundary matcher and git agree on the real root gitignore for the output shapes of the worktree",()=>{
 const text=readFileSync(join(import.meta.dir,"..","..","..","..","..","..","..","..","..","..",".gitignore"),"utf8"),root=temporary(),ignore=compileIgnoreV1(text);
 writeFileSync(join(root,".gitignore"),text);spawnSync("git",["-C",root,"init","-q"]);
 const rels=[["🧰️framework/x/📦️packages/🦀️rust/dist",true],["a/b/cargo-artifacts-9",true],["a/pkg",true],["🧬semio/x",true],[".🧬semio/🌐hub/play-cdn-1122/pinned/site-build.log",false],["👴️leutwiler/p/.lake/build",true],["🧰️framework/src/main.rs",false],["a/📦️packages/🦀️rust/Cargo.toml",false]] as const;
 for(const [rel,directory] of rels){const path=join(root,...rel.split("/"));if(directory)mkdirSync(path,{recursive:true});else{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"x");}}
 const gitSays=buildOutputsGitIgnoredV1(root,rels.map(row=>row[0]))!;
 for(const [rel,directory] of rels)expect(!sharedV1(rel,directory,ignore),rel).toBe(gitSays.has(rel));
});

test("holders come from one process table read; a machine that cannot tell answers null",()=>{
 const paths=["/w/dist","/w/pkg"],table="p10\nn/w/dist/a.wasm\nn/other\np11\nn/w/pkg\np12\nn/w/distant\n";
 const spawn=()=>({status:0,stdout:table});
 expect(buildOutputsHoldersV1(paths,"darwin",spawn as never)).toEqual(new Map([["/w/dist",[10]],["/w/pkg",[11]]]));
 expect(buildOutputsHoldersV1(paths,"win32",spawn as never)).toBeNull();
 expect(buildOutputsHoldersV1(paths,"darwin",(()=>({status:null,error:new Error("no lsof")})) as never)).toSatisfy((value:unknown)=>value===null||value instanceof Map);
});

test("a link is never followed, git silence removes nothing, progress and cancellation end the run between rows",()=>{
 const now=Date.now(),root=build(now),fake=fakePorts(root,{});
 symlinkSync(join(root,"fresh"),join(root,"linked"));
 expect(buildOutputsDiscoverV1(root,policy).rows.some(row=>row.rel.startsWith("linked"))).toBe(false);
 expect(buildOutputsListV1(root,policy,{...fake,ignored:()=>null})).toMatchObject({rows:[],unverified:true});
 expect(buildOutputsListV1(root,policy,{...fake,tracked:()=>null})).toMatchObject({rows:[],unverified:true});
 const found=buildOutputsListV1(root,policy,fake),seen:number[]=[];let calls=0;
 const done=buildOutputsCollectV1(root,policy,now,fake,{eligible:found.rows,cancelled:()=>++calls>2,progress:event=>seen.push(event.done)});
 expect(done.note).toBe("cancelled");expect(seen).toEqual([1,2]);expect(done.rows).toHaveLength(2);
 const late=buildOutputsCollectV1(root,policy,now,fake,{eligible:found.rows,deadline:Date.now()-1});
 expect(late.note).toBe("timed out");expect(late.rows).toEqual([]);
 const need=buildOutputsCollectV1(root,policy,now,fake,{eligible:found.rows,dryRun:true,until:()=>true});
 expect(need.rows).toEqual([]);
 const failing=buildOutputsCollectV1(root,policy,now,{...fake,remove:()=>{throw Object.assign(Error("busy"),{code:"EBUSY"});}},{eligible:found.rows});
 expect(failing.rows.filter(row=>row.state==="failed").every(row=>row.reason==="remove-failed"&&row.error==="EBUSY")).toBe(true);
 expect(failing.bytes).toBe(0);
});

test("collect of the fleet gate frees build outputs after the cheaper tiers, only below the reclaim trigger and until the target, and the census splits the worktree",()=>{
 const home=temporary(),entry=join(home,"entry"),directory=join(home,"mesh"),now=Date.now(),worktree=build(now);
 mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 const environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere"),XDG_CACHE_HOME:join(home,".cache"),LOCALAPPDATA:join(home,"AppData","Local")},fake=fakePorts(worktree,holdersOf(worktree));
 const dist=join(worktree,"crate","📦️packages","🦀️rust","dist"),wasm=join(worktree,"wasm","pkg");
 const census=meshDiskCensusV1("macos",environment,20_000,fake);
 const outputs=census.find(row=>row.name==="build-outputs")!,source=census.find(row=>row.name==="worktree-source")!;
 expect(outputs.tier).toBe(7);expect(outputs.bytes).toBeGreaterThan(8000);expect(source.tier).toBeNull();expect(source.bytes).toBeGreaterThan(0);
 const whole=meshDiskCensusV1("macos",{...environment,SEMIO_FLEET_ENTRY_DIR:join(home,"plain")},20_000,fake);
 expect(whole.find(row=>row.name==="build-outputs")).toMatchObject({bytes:0,files:0});
 const floor=24*GIB,above=meshCollectV1(directory,"macos",environment,floor,now,{...noRealCommands,free:()=>30*GIB,outputs:{...noRealCommands.outputs,...fake}});
 expect(above.outputs).toEqual([]);expect(existsSync(dist)).toBe(true);
 const need=meshCollectV1(directory,"macos",environment,floor,now,{...noRealCommands,free:()=>10*GIB+(existsSync(dist)?0:30*GIB),outputs:{...noRealCommands.outputs,...fake}});
 expect(validate("CollectResult",need)).toBe(true);
 expect(existsSync(dist)).toBe(false);expect(existsSync(wasm)).toBe(true);
 expect(need.steps.at(-1)).toMatchObject({tier:7,name:"build-outputs"});
 expect(need.outputs!.filter(row=>row.state==="removed").map(row=>row.rel)).toEqual(["crate/📦️packages/🦀️rust/dist"]);
 expect(need.outputs!.some(row=>row.state==="kept"&&row.reason==="young")).toBe(false);
 const lines=readFileSync(join(directory,"collect.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line)).filter(row=>row.name==="build-outputs"&&row.state==="removed");
 expect(lines).toHaveLength(1);expect(lines[0].en).toContain("Removed build output");expect(lines[0].de).toContain("entfernt");
 const stuck=meshCollectV1(directory,"macos",environment,floor,now,{...noRealCommands,free:()=>10*GIB,outputs:{...noRealCommands.outputs,...fake}});
 expect(validate("CollectResult",stuck)).toBe(true);
 expect(stuck.outputs!.map(row=>row.state)).toContain("removed");
 expect(stuck.reached).toBe(false);expect(stuck.blocked.every(row=>["census-only","not-aged","newest-seals-kept","young","image-held","build-output-held"].includes(row.reason))).toBe(true);
 const granted=build(now),grantedEntry=join(home,"entry2");mkdirSync(grantedEntry,{recursive:true});writeFileSync(join(grantedEntry,"entry.json"),JSON.stringify({version:1,worktree:granted,bootVersion:30}));
 const live=meshCollectV1(directory,"macos",{...environment,SEMIO_FLEET_ENTRY_DIR:grantedEntry},floor,now,{...noRealCommands,free:()=>10*GIB,outputs:{...noRealCommands.outputs,...fakePorts(granted,{})}});
 expect(live.outputs!.filter(row=>row.state==="removed").length).toBeGreaterThanOrEqual(4);
 expect(existsSync(join(granted,"crate","📦️packages","🦀️rust","dist"))).toBe(false);
 const fresh=build(now);writeFileSync(join(grantedEntry,"entry.json"),JSON.stringify({version:1,worktree:fresh,bootVersion:30}));
 const cancelled=meshCollectV1(directory,"macos",{...environment,SEMIO_FLEET_ENTRY_DIR:grantedEntry},floor,now,{...noRealCommands,free:()=>10*GIB,cancelled:()=>true,outputs:{...noRealCommands.outputs,...fakePorts(fresh,{})}});
 expect(cancelled.cancelled).toBe(true);expect(existsSync(join(fresh,"crate","📦️packages","🦀️rust","dist"))).toBe(true);
});

test("a machine that cannot list holders (Windows) tries the removal: every unheld part goes, every held part stays whole, and a fully held output stays",()=>{
 const make=()=>{const root=temporary(),output=join(root,"🗑️generated");mkdirSync(join(output,"wasm"),{recursive:true});mkdirSync(join(output,"live"),{recursive:true});writeFileSync(join(output,"wasm","a.wasm"),"x".repeat(4096));writeFileSync(join(output,"live","held.exe"),"y".repeat(4096));writeFileSync(join(output,"live","b.pdb"),"z".repeat(4096));return {root,output};};
 const holding=(held:string)=>(from:string,to:string)=>{if(existsSync(held)&&(held===from||held.startsWith(from+sep)))throw Object.assign(new Error("busy"),{code:"EBUSY"});renameSync(from,to);};
 const {output}=make();
 expect(buildOutputsTryRemoveV1(output,{move:holding(join(output,"live","held.exe"))})).toBeGreaterThan(0);
 expect(existsSync(join(output,"wasm"))).toBe(false);expect(existsSync(join(output,"live","b.pdb"))).toBe(false);
 expect(existsSync(join(output,"live","held.exe"))).toBe(true);expect(readFileSync(join(output,"live","held.exe"),"utf8")).toBe("y".repeat(4096));
 const free=make();expect(buildOutputsTryRemoveV1(free.output)).toBe(0);expect(existsSync(free.output)).toBe(false);
 const mixed=make();
 const row={rel:"🗑️generated",kind:"directory" as const,path:mixed.output,local:true},old=new Date(Date.now()-48*HOUR);
 for(const path of [join(mixed.output,"wasm","a.wasm"),join(mixed.output,"live","held.exe"),join(mixed.output,"live","b.pdb"),join(mixed.output,"wasm"),join(mixed.output,"live"),mixed.output])utimesSync(path,old,old);
 const ports={ignored:()=>new Set<string>(),tracked:()=>new Set<string>(),open:()=>null,remove:()=>{throw new Error("a tree of unknown holders is never removed outright");},tryRemove:(path:string)=>buildOutputsTryRemoveV1(path,{move:holding(join(mixed.output,"live","held.exe"))})};
 const result=buildOutputsCollectV1(mixed.root,policy,Date.now(),ports,{eligible:[row]});
 expect(result.rows[0]!.state).toBe("removed");expect(result.rows[0]!.bytes).toBeGreaterThan(0);expect(result.bytes).toBe(result.rows[0]!.bytes);
 expect(existsSync(join(mixed.output,"live","held.exe"))).toBe(true);expect(existsSync(join(mixed.output,"wasm"))).toBe(false);
 const keptOnly=make();for(const path of [join(keptOnly.output,"wasm","a.wasm"),join(keptOnly.output,"wasm"),join(keptOnly.output,"live","held.exe"),join(keptOnly.output,"live","b.pdb"),join(keptOnly.output,"live"),keptOnly.output])utimesSync(path,old,old);
 const blocked=buildOutputsCollectV1(keptOnly.root,policy,Date.now(),{...ports,tryRemove:path=>buildOutputsTryRemoveV1(path,{move:()=>{throw new Error("busy");}})},{eligible:[{...row,path:keptOnly.output}]});
 expect(blocked.rows[0]).toMatchObject({state:"kept",reason:"in-use"});
 const without=buildOutputsCollectV1(mixed.root,policy,Date.now(),{...ports,tryRemove:undefined},{eligible:[{...row,path:keptOnly.output}]});
 expect(without.rows[0]).toMatchObject({state:"kept",reason:"holders-unknown"});
});
