import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {spawnSync} from "node:child_process";
import {copyFileSync,existsSync,readFileSync,mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {constants} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {createHash} from "node:crypto";
import {bootstrapSeedArgumentsV1,prelaunchOutcomeV1,prelaunchV1,publicationAccessV1,replaceableBootstrapExecutableV1} from "../🟨️.mjs";
import launcher from "../🧬️schema/🔣️.json" with {type:"json"};
import {launcherSeedV1} from "../../../💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs";
import installation from "../../../💻️client/🔌️mcp/📥️installation/🧬️schema/🔣️.json" with {type:"json"};
import {provisionBootstrapRuntimeV1} from "../🧊️runtime.mjs";
import {prepareBootstrapWorkspaceV1} from "../🔗️workspace.mjs";
import {declaredLauncherVersionV1,launcherVerdictV1} from "../../🔖️current/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("publication flushes a file with write access where the platform demands it",()=>{
 const db=new Database(":memory:");
 try{
  for(const row of fixture.flush){
   const expected=db.query("select case ?1 when 'read-write' then ?2 else ?3 end flags").get(row.access,constants.O_RDWR,constants.O_RDONLY) as {flags:number};
   expect(publicationAccessV1(row.platform),row.platform).toBe(expected.flags);
  }
 }finally{db.close();}
});

test("the bootstrap compiles only the fixed seed with literal argv",()=>{
 const {source,output,argv}=fixture.compiler,db=new Database(":memory:");
 try{
  const actual=bootstrapSeedArgumentsV1(source,output);
  expect(actual).toEqual(argv);
  const expected=db.query("select json_array('--edition=2024','--crate-type=bin','--crate-name','repo_seed','-Copt-level=2','-Cstrip=symbols',?1,'-o',?2) argv").get(source,output) as {argv:string};
  expect(actual).toEqual(JSON.parse(expected.argv));
 }finally{db.close();}
});

test("the pristine source namespace resolves its package and refuses foreign content",async()=>{
 const parent=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!parent)throw Error("Owned seed fixture scratch directory required");
 const root=mkdtempSync(join(parent,"seed-")),row=fixture.workspace,member=join(root,row.path);
 try{
  mkdirSync(member);
  writeFileSync(join(root,"package.json"),JSON.stringify({workspaces:[row.path]}));
  writeFileSync(join(member,"package.json"),JSON.stringify({name:row.name,type:"module",exports:row.entry}));
  writeFileSync(join(member,row.entry),"export default "+JSON.stringify(row.value)+"\n");
  prepareBootstrapWorkspaceV1(root,()=>{});
  const owned=join(root,"node_modules",row.name);
  expect(realpathSync(owned)).toBe(realpathSync(member));
  const result=Bun.spawnSync([process.execPath,"-e","import value from "+JSON.stringify(row.name)+"; console.log(value)"],{cwd:root,env:process.env,stdout:"pipe",stderr:"pipe"});
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  expect(result.stdout.toString().trim()).toBe(row.value);
  rmSync(owned);
  mkdirSync(owned);
  writeFileSync(join(owned,"untouched"),"retained");
  expect(()=>prepareBootstrapWorkspaceV1(root,()=>{})).toThrow("Foreign workspace package");
  expect(existsSync(join(owned,"untouched"))).toBe(true);
 }finally{rmSync(root,{recursive:true});}
});

test("a managed link whose image generation is gone or stale is dropped so the native stage does not need the image",()=>{
 const parent=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!parent)throw Error("Owned seed fixture scratch directory required");
 const row=fixture.workspace,source=join(import.meta.dir,"..","..","..","..","..","..","..").replaceAll("\\","/"),library=join(source,"\u{1F9F0}\uFE0Fframework/\u{1F6CD}\uFE0Fproducts/\u{1F991}\uFE0Frepo/\u{1F528}\uFE0Fmodules/\u{1F4DA}\uFE0Flibrary/\u26A1\uFE0Fcaching/"),budget="\u{1F4BE}\uFE0Fstorage/\u{1F512}\uFE0Fenforcement/\u{1F4E6}\uFE0Fbudget/\u{1F523}\uFE0Fpolicy.json",bun="\u{1F680}\uFE0Fbootstrap/\u{1F4E6}\uFE0Fdependencies/\u{1F50C}\uFE0Fmanagers/\u{1F35E}\uFE0Fbun/\u{1F523}\uFE0F.json";
 const root=realpathSync(mkdtempSync(join(parent,"dangling-"))),member=join(root,row.path);
 try{
  mkdirSync(member);
  writeFileSync(join(root,"package.json"),JSON.stringify({workspaces:[row.path]}));
  writeFileSync(join(member,"package.json"),JSON.stringify({name:row.name,type:"module",exports:row.entry}));
  for(const [from,to] of [[join(library,budget),join(root,"\u{1F9F0}\uFE0Fframework/\u{1F6CD}\uFE0Fproducts/\u{1F991}\uFE0Frepo/\u{1F528}\uFE0Fmodules/\u{1F4DA}\uFE0Flibrary/\u26A1\uFE0Fcaching",budget)],[join(library,bun),join(root,"\u{1F9F0}\uFE0Fframework/\u{1F6CD}\uFE0Fproducts/\u{1F991}\uFE0Frepo/\u{1F528}\uFE0Fmodules/\u{1F4DA}\uFE0Flibrary/\u26A1\uFE0Fcaching",bun)]]){mkdirSync(dirname(to),{recursive:true});copyFileSync(from,to);}
  const namespace=join(root,".cache/b/d/m/j"),managed=join(namespace,"0123456789abcdef0123","node_modules");
  mkdirSync(join(root,".cache/b/d/m"),{recursive:true});
  symlinkSync(managed,join(root,"node_modules"),"dir");
  prepareBootstrapWorkspaceV1(root,()=>{});
  expect(realpathSync(join(root,"node_modules",row.name))).toBe(realpathSync(member));
  rmSync(join(root,"node_modules"),{recursive:true});
  const stale=join(root,".cache/b/d/m/i/0123456789abcdef0123","node_modules");
  mkdirSync(stale,{recursive:true});
  symlinkSync(stale,join(root,"node_modules"),"dir");
  prepareBootstrapWorkspaceV1(root,()=>{});
  expect(realpathSync(join(root,"node_modules",row.name))).toBe(realpathSync(member));
  rmSync(join(root,"node_modules"),{recursive:true});
  symlinkSync(join(parent,"foreign-missing-target"),join(root,"node_modules"),"dir");
  expect(()=>prepareBootstrapWorkspaceV1(root,()=>{})).toThrow();
  rmSync(join(root,"node_modules"));
  mkdirSync(managed,{recursive:true});
  symlinkSync(managed,join(root,"node_modules"),"dir");
  const previousState=process.env.SEMIO_MACHINE_STATE_DIRECTORY, alternate=join(root,"alternate");
  try {
   process.env.SEMIO_MACHINE_STATE_DIRECTORY=alternate;
   const db=new Database(":memory:");
   try { for(const row of fixture.coldNamespace){const expected=db.query("SELECT ? = ? AS retained").get(row.kind,"absent") as {retained:number};expect(Boolean(expected.retained),row.kind).toBe(row.retained);} } finally { db.close(); }
   prepareBootstrapWorkspaceV1(root,()=>{});
   expect(realpathSync(join(root,"node_modules"))).toBe(realpathSync(managed));
   mkdirSync(alternate);
   symlinkSync(join(root,".cache/b"),join(alternate,"b"),"dir");
   expect(()=>prepareBootstrapWorkspaceV1(root,()=>{})).toThrow("Physical workspace namespace required");
   expect(realpathSync(join(root,"node_modules"))).toBe(realpathSync(managed));
  } finally {
   if(previousState===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=previousState;
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

const executable=(text:string)=>Buffer.concat([Buffer.from(process.platform==="linux"?"7f454c46":process.platform==="win32"?"4d5a0000":"cffaedfe","hex"),Buffer.from(text)]);

test("bootstrap only replaces launcher seeds and entries owned by the installation directory",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"publication-")),bin=join(root,"bin"),db=new Database(":memory:");
 try{
  mkdirSync(join(bin,"artifacts"),{recursive:true});
  writeFileSync(join(bin,"artifacts","repo"),executable(installation.$defs.Protocol.const.launcherSeed.marker));
  writeFileSync(join(root,"foreign"),"external file");
  for(const row of fixture.publication){
   const path=join(bin,row.name);
   if(row.kind==="file")writeFileSync(path,executable(installation.$defs.Protocol.const.launcherSeed.marker));
   if(row.kind==="native")writeFileSync(path,executable("repo native frontend"));
   if(row.kind==="foreign")writeFileSync(path,"external file");
   if(row.kind==="directory")mkdirSync(path);
   if(row.target)symlinkSync(row.target,path,row.kind==="directory-link"?"dir":"file");
   const expected=db.query("select case when ?1 in ('missing','file') then 1 when ?1='link' and ?2='artifacts/repo' then 1 else 0 end ok").get(row.kind,row.target??"") as {ok:number};
   expect(Boolean(expected.ok)).toBe(row.replaceable);
   expect(replaceableBootstrapExecutableV1(path),row.name).toBe(row.replaceable);
  }
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("the compiled seed plans the shared standalone routes",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"routes-")),binary=join(root,"seed");
 try{
  const environment={...process.env,SEMIO_SEED_ROOT:root,SEMIO_SEED_RUNTIME:process.execPath,SEMIO_SEED_LAUNCHER_VERSION:fixture.version.launcher,SEMIO_SEED_BUILD:join(root,"build.ts"),SEMIO_SEED_WORKSPACE:join(root,"workspace.ts"),SEMIO_SEED_REGISTRY:"registry.json",SEMIO_SEED_AUTHORITY_SHA256:"0".repeat(64)};
  const build=spawnSync("rustc",bootstrapSeedArgumentsV1(join(import.meta.dir,"..","🦀️.rs"),binary),{env:environment,encoding:"utf8"});
  expect(build.status,build.stderr).toBe(0);
  expect(launcherSeedV1(binary,process.platform),"the compiled seed carries the identity marker").toBe(true);
  for(const row of fixture.routes){
   const run=spawnSync(binary,["--semio-seed-route",...row.argv],{env:environment,encoding:"utf8"});
   expect(run.stdout.trim(),row.argv.join(" ")).toBe(row.route);
  }
  const reported=spawnSync(binary,["--version"],{env:environment,encoding:"utf8"});
  expect(reported.status,reported.stderr).toBe(0);
  const db=new Database(":memory:");
  try{
   const expected=db.query("select printf('repo launcher %s (contract 1), seed, runtime %s, root %s',?1,?2,?3) en,printf('repo Launcher %s (Vertrag 1), Starter-Seed, Laufzeit %s, Wurzel %s',?1,?2,?3) de").get(fixture.version.launcher,process.execPath,root) as {en:string;de:string};
   expect(reported.stdout.trim().split("\n")).toEqual([expected.en,expected.de]);
   expect(fixture.version.lines.map(line=>line.replace("{runtime}",process.execPath).replace("{root}",root))).toEqual([expected.en,expected.de]);
  }finally{db.close();}
  expect(launcherVerdictV1(reported.stdout,fixture.version.launcher)).toEqual({current:true,installed:fixture.version.launcher});
  expect(launcherVerdictV1(reported.stdout,"7.8.10").current).toBe(false);
  const refused=spawnSync(binary,["mcp"],{env:environment,encoding:"utf8"});
  expect(refused.status).toBe(2);
  expect(refused.stderr).toContain("repo run repo-mcp:install");
  const native=spawnSync(binary,["--language=de","micro-commit","diff"],{env:environment,encoding:"utf8"});
  expect(native.status).toBe(2);
  expect(native.stderr).toContain("repo micro-commit needs the full native command");
  expect(native.stderr).toContain("repo run repo-mcp:install");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the seed reports the version the Go launcher declares",()=>{
 expect(declaredLauncherVersionV1(fixture.version.go)).toBe(fixture.version.launcher);
 expect(declaredLauncherVersionV1("package launcher\n// const Version = \"1.0\"\n")).toBeUndefined();
});

test("the pinned runtime is found in the declared machine state before the user cache",async()=>{
 if(process.platform==="win32")return;
 const base=mkdtempSync(join(realpathSync(tmpdir()),"s-")),saved={state:process.env.SEMIO_MACHINE_STATE_DIRECTORY,cache:process.env.SEMIO_RUNTIME_CACHE};
 try{
  const root=join(base,"checkout"),state=join(base,"state"),cache=join(base,"cache"),row=fixture.runtime;
  const libc=process.platform==="linux"?(process.report.getReport().header.glibcVersionRuntime?"gnu":"musl"):"any";
  const sha=createHash("sha256").update("pinned").digest("hex"),executable=process.platform==="win32"?"bun.exe":"bun";
  const registry={contract:1,selected:"bun",cache:{environment:"SEMIO_RUNTIME_CACHE",mirrorEnvironment:"SEMIO_RUNTIME_MIRROR",toolsPartition:[".cache","b","t","m"],user:["semio","runtimes"],maximumPathLength:256},runtimes:{bun:{version:row.version,download:{base:"https://example.invalid",maximumExtractedBytes:1<<20},distributions:[{platform:process.platform,arch:process.arch,libc,sha256:sha,archive:"bun-x.zip",bytes:1}]}}};
  const place=(directory:string)=>{
   mkdirSync(directory,{recursive:true});
   copyFileSync(process.execPath,join(directory,executable));
   const bytes=readFileSync(process.execPath);
   writeFileSync(join(directory,".toolchain.json"),JSON.stringify({archive:sha,executable:createHash("sha256").update(bytes).digest("hex"),bytes:bytes.length}));
  };
  mkdirSync(root);
  place(join(state,"b","t","m","bun",sha));
  place(join(cache,"semio","runtimes","bun",sha));
  process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;
  process.env.SEMIO_RUNTIME_CACHE=join(cache,"semio","runtimes");
  const found=await provisionBootstrapRuntimeV1(root,registry,new AbortController().signal,()=>{},async()=>{});
  expect(found.path).toBe(join(state,"b","t","m","bun",sha,executable));
 }finally{
  for(const [name,value] of [["SEMIO_MACHINE_STATE_DIRECTORY",saved.state],["SEMIO_RUNTIME_CACHE",saved.cache]] as const)value===undefined?delete process.env[name]:process.env[name]=value;
  rmSync(base,{recursive:true,force:true});
 }
});

test("a seed whose runtime lies inside an unmounted cache image runs the cached runtime of the same digest, and refuses bilingually when no verified copy exists",()=>{
 if(process.platform==="win32")return;
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"fallback-")),binary=join(root,"seed"),sha=createHash("sha256").update("pinned").digest("hex"),cache=join(root,"cache");
 try{
  const missing=join(root,"image","bun",sha,"bun"),environment={...process.env,SEMIO_SEED_ROOT:root,SEMIO_SEED_RUNTIME:missing,SEMIO_SEED_LAUNCHER_VERSION:fixture.version.launcher,SEMIO_SEED_BUILD:join(root,"build.ts"),SEMIO_SEED_WORKSPACE:join(root,"workspace.ts"),SEMIO_SEED_REGISTRY:"registry.json",SEMIO_SEED_AUTHORITY_SHA256:"0".repeat(64),SEMIO_RUNTIME_CACHE:cache};
  const build=spawnSync("rustc",bootstrapSeedArgumentsV1(join(import.meta.dir,"..","🦀️.rs"),binary),{env:environment,encoding:"utf8"});
  expect(build.status,build.stderr).toBe(0);
  const probe=()=>spawnSync(binary,["--semio-seed-probe"],{env:environment,encoding:"utf8"});
  const none=probe();expect(none.status).toBe(2);expect(none.stderr).toContain("Repository bootstrap failed / Repo-Einrichtung fehlgeschlagen");
  const directory=join(cache,"bun",sha);mkdirSync(directory,{recursive:true});
  writeFileSync(join(directory,"bun"),"#!/bin/sh\necho cached-runtime\n",{mode:0o755});
  const unverified=probe();expect(unverified.status,"a copy without its receipt is not used").toBe(2);
  writeFileSync(join(directory,".toolchain.json"),JSON.stringify({archive:"f".repeat(64)}));
  expect(probe().status,"a receipt of another archive is not used").toBe(2);
  writeFileSync(join(directory,".toolchain.json"),JSON.stringify({archive:sha}));
  const cached=probe();expect(cached.status,cached.stderr).toBe(0);expect(cached.stdout.trim()).toBe("cached-runtime");
 }finally{rmSync(root,{recursive:true,force:true});}
},120_000);

test("a seed whose runtime lies below Documents on macOS runs the cached runtime of the same digest and keeps the seeded one elsewhere",()=>{
 if(process.platform!=="darwin")return;
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"guarded-")),binary=join(root,"seed"),sha=createHash("sha256").update("pinned").digest("hex"),cache=join(root,"cache");
 try{
  const place=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,`#!/bin/sh\necho ${text}\n`,{mode:0o755});};
  const guarded=join(root,"Documents","image","bun",sha,"bun"),open=join(root,"elsewhere","bun",sha,"bun");
  place(guarded,"seeded");place(open,"seeded");place(join(cache,"bun",sha,"bun"),"cached-runtime");writeFileSync(join(cache,"bun",sha,".toolchain.json"),JSON.stringify({archive:sha}));
  const run=(runtime:string)=>{
   const environment={...process.env,HOME:root,SEMIO_SEED_ROOT:root,SEMIO_SEED_RUNTIME:runtime,SEMIO_SEED_LAUNCHER_VERSION:fixture.version.launcher,SEMIO_SEED_BUILD:join(root,"build.ts"),SEMIO_SEED_WORKSPACE:join(root,"workspace.ts"),SEMIO_SEED_REGISTRY:"registry.json",SEMIO_SEED_AUTHORITY_SHA256:"0".repeat(64),SEMIO_RUNTIME_CACHE:cache};
   const build=spawnSync("rustc",bootstrapSeedArgumentsV1(join(import.meta.dir,"..","🦀️.rs"),binary),{env:{...environment,HOME:process.env.HOME},encoding:"utf8"});
   expect(build.status,build.stderr).toBe(0);
   return spawnSync(binary,["--semio-seed-probe"],{env:environment,encoding:"utf8"});
  };
  expect(run(guarded).stdout.trim()).toBe("cached-runtime");
  expect(run(open).stdout.trim()).toBe("seeded");
 }finally{rmSync(root,{recursive:true,force:true});}
},120_000);

test("an exit status of repo prelaunch maps to the outcome the schema declares and nothing else passes",()=>{
 for(const row of fixture.prelaunch.outcomes)expect(prelaunchOutcomeV1(row.status),String(row.status)).toBe(row.outcome);
 const declared=launcher.const.prelaunch.exitCodes;
 for(const [outcome,status] of Object.entries(declared))expect(prelaunchOutcomeV1(status),outcome).toBe(outcome);
});

test("the pre-launch texts exist in English and German for every report and the report is never silent",async()=>{
 const texts=launcher.const.prelaunch.texts;
 for(const key of ["clean","broken","cancelled","absent","stale","failed"]){expect(texts[key].en.length,key).toBeGreaterThan(0);expect(texts[key].de.length,key).toBeGreaterThan(0);}
 for(const row of fixture.prelaunch.runs){
  const said:string[][]=[],calls:string[][]=[],statuses=[...row.statuses];
  const host={exists:()=>row.exists,status:async(_binary:string,args:string[])=>{calls.push(args);return statuses.shift() as number|null;}};
  const outcome=await prelaunchV1("/installed/repo",undefined,host,(english,german)=>said.push([english,german]));
  expect(outcome,row.name).toBe(row.outcome);
  expect(calls,row.name).toEqual(row.calls);
  expect(said.length,row.name).toBe(1);
  const wanted=texts[row.say];
  expect(said[0][0].startsWith(wanted.en.split("{")[0]),row.name).toBe(true);
  expect(said[0][1].startsWith(wanted.de.split("{")[0]),row.name).toBe(true);
 }
});
