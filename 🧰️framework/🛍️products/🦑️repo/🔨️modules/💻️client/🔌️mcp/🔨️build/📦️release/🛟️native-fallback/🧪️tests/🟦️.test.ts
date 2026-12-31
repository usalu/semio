import {expect,test} from "bun:test";
import {ImageDegradedErrorV1} from "../../../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📐️elastic/🟦️.ts";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {nativeFallbackArgumentsV1,nativeFallbackCacheRootV1,nativeFallbackChainRefusalV1,nativeFallbackChainV1,nativeFallbackDecisionV1,nativeFallbackDirectoryV1,nativeFallbackEnvironmentV1,nativeFallbackJobserverV1,nativeFallbackJobsV1,nativeFallbackNoticeV1,nativeFallbackReasonV1,NativeFallbackFactsV1,nativeFallbackVerdictV1} from "../🟦️.ts";
import {closeCargoInvocationV1} from "../../../../../../📚️library/🏗️build/🦀️cargo-closure/🔌️invocation/🟦️.ts";
import {privatePoolV1} from "../../../../../../📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🎰️jobserver/🟦️.ts";
import {readLookupsV1} from "../../../../../../📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🟦️.ts";
import rows from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

test("the decision follows the vectors and the SQL oracle",()=>{
 const database=new Database(":memory:");
 try{
  for(const row of rows.decisions){
   const decided=nativeFallbackDecisionV1(row.platform,new Error(row.message),row.environment,rows.refusals);
   const oracle=database.query("select case when ?1='darwin' and exists(select 1 from json_each(?3) where instr(?2,value)>0) and ?4<>'off' then 1 else 0 end as fallback").get(row.platform,row.message,JSON.stringify(rows.refusals),(row.environment as Record<string,string>).SEMIO_REPO_NATIVE_FALLBACK??"") as {fallback:number};
   expect(decided,row.name).toBe(row.fallback);
   expect(Boolean(oracle.fallback),row.name).toBe(row.fallback);
  }
 }finally{database.close();}
});

test("the refusal text of the directory protocol and the declared custody-absent refusals are the triggers",()=>{
 expect(nativeFallbackDecisionV1("darwin",Error("Case-sensitive host filesystem required for a directory partition"),{})).toBe(true);
 expect(nativeFallbackDecisionV1("darwin",Error("another"),{})).toBe(false);
 for(const refusal of schema.definitions.Protocol.const.custodyAbsent)expect(nativeFallbackDecisionV1("darwin",Error(`Internal error: ${refusal}`),{})).toBe(true);
});

test("the typed degraded cache image notice of the budget routes into the native fallback lane",()=>{
 const degraded=new ImageDegradedErrorV1("rust",8*1073741824,5e9);
 expect(degraded.code).toBe("image-degraded");
 expect(nativeFallbackDecisionV1("darwin",degraded,{})).toBe(true);
 expect(nativeFallbackDecisionV1("darwin",degraded,{SEMIO_REPO_NATIVE_FALLBACK:"off"})).toBe(false);
 expect(nativeFallbackDecisionV1("linux",degraded,{})).toBe(false);
});

test("arguments, directory and environment are declared",()=>{
 for(const row of rows.arguments)expect(nativeFallbackArgumentsV1(row.manifest)).toEqual(row.argv);
 for(const row of rows.directory)expect(nativeFallbackDirectoryV1(row.home,row.digest)).toBe(row.path);
 const environment=nativeFallbackEnvironmentV1({RUSTC_WRAPPER:"repo",KEEP:"1"},"/c/d");
 expect(environment).toMatchObject({KEEP:"1",RUSTC_WRAPPER:"",CARGO_BUILD_RUSTC_WRAPPER:"",RUSTC:"rustc",CARGO_BUILD_RUSTC:"rustc",CARGO_TARGET_DIR:"/c/d/t",CARGO_BUILD_BUILD_DIR:"/c/d/b"});
 expect(nativeFallbackNoticeV1()).toContain(schema.definitions.Protocol.const.notice.de);
 expect(nativeFallbackNoticeV1()).toContain(schema.definitions.Protocol.const.notice.en);
});

test("an undersized Darwin parent image still reaches the ordinary compiler case probe",()=>{
 const release=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8");
 const preflight=release.slice(release.indexOf("async function compilerPartitionUsableV1"),release.indexOf("async function produceReleaseWithFallbackV1"));
 expect(preflight).toContain("repositoryQuotedDarwinCompilerPlacementV1(options.workspace)");
 expect(preflight).toContain("if(placement&&repositoryFundedDarwinCompilerPresentV1(placement))return true;");
 expect(preflight).toContain("return repositoryCompilerCaseUsableV1(options.workspace,options.control);");
});

test("the release build continues through the same staging, signing and publication",()=>{
 const release=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8");
 expect(release).toContain("nativeFallbackDecisionV1(process.platform,error,process.env)");
 const native=release.slice(release.indexOf("const compileNative"),release.indexOf("await shareBuiltArtifactsV1"));
 expect(native).toContain("stageFrozenRepoReleaseV1(");
 expect(native).toContain("requireExecutableCaptureV1(paths)");
 expect(release).toContain("native?compileNative:compile");
});

test("the failure reason names the first compiler error on its first line and carries the bounded tail",()=>{
 const output=["   Compiling a v0.1.0","error[E0599]: no method named `iter` found for struct `Listing`","  --> src/lib.rs:115:17","error: could not compile `a` (lib) due to 1 previous error","warning: build failed, waiting for other jobs to finish..."].join("\n"),failure=Object.assign(Error("repo:install failed (101)"),{tail:"x".repeat(5000)+output});
 const reason=nativeFallbackReasonV1(failure);
 expect(reason.split("\n")[0]).toBe("repo:install failed (101): error[E0599]: no method named `iter` found for struct `Listing`");
 expect(reason.endsWith("waiting for other jobs to finish...")).toBe(true);
 expect(reason.length).toBeLessThanOrEqual(400+2+schema.definitions.Protocol.const.causeCharacters+1+schema.definitions.Protocol.const.tailCharacters);
 const plain=Object.assign(Error("repo:install failed (101)"),{tail:"linker failed\nerror: could not compile `a`"});
 expect(nativeFallbackReasonV1(plain).split("\n")[0]).toBe("repo:install failed (101)");
 expect(nativeFallbackReasonV1(Object.assign(Error("x"),{tail:"error: linking with `cc` failed"})).split("\n")[0]).toBe("x: error: linking with `cc` failed");
 expect(nativeFallbackReasonV1(Error("plain"))).toBe("plain");
});

test("the first compiler error line agrees with an independent regular expression engine",()=>{
 const output=["warning: unused","error: could not compile `a`","error[E0432]: unresolved import `x`","error: linking failed"].join("\n"),policy=schema.definitions.Protocol.const;
 const python=Bun.spawnSync(["python3","-c","import re,sys\npattern=re.compile(sys.argv[1])\nprint(next((row.strip() for row in sys.stdin.read().split('\\n') if pattern.search(row.strip())),''))",policy.causePattern],{stdin:new TextEncoder().encode(output)});
 expect(nativeFallbackReasonV1(Object.assign(Error("f"),{tail:output})).split("\n")[0]).toBe(`f: ${python.stdout.toString().trim()}`);
});

test("the native compile does not shadow the published binary path with the observed executable",()=>{
 const release=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),native=release.slice(release.indexOf("const compileNative="),release.indexOf("await shareBuiltArtifactsV1"));
 expect(native).toContain("destination:dirname(binary)");
 expect(native).not.toMatch(/const \[binary\b/u);
});

const wrapped=(input:Record<string,unknown>)=>({RUSTC_WRAPPER:"/w/shim",SEMIO_UNIT_CACHE_ROOT:String(input.cacheRoot),SEMIO_UNIT_CACHE_LANE:String(input.lane)});

test("the cache root, the verdict on a failed build and the chain switches follow the vectors and an independent model",()=>{
 for(const row of rows.cacheRoot)expect(nativeFallbackCacheRootV1(row.home)).toBe(row.path);
 for(const row of rows.verdict){
  const facts=new NativeFallbackFactsV1();for(const line of row.lines)facts.line(line);
  expect(nativeFallbackVerdictV1(facts),row.name).toBe(row.verdict);
 }
 expect(nativeFallbackVerdictV1(undefined)).toBe("fail");
 const oracle=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️oracle.py")]);
 expect(oracle.exitCode,oracle.stderr.toString()).toBe(0);
 for(const row of rows.chain)expect(Object.keys(nativeFallbackChainV1({directory:"/d",home:"/h",environment:row.environment,wrap:wrapped as never})).length>0,row.name).toBe(row.active);
});

test("the chain names the machine-local cache, the lane below the build directory, the checkout, the frame and the jobs",()=>{
 const seen:Record<string,unknown>[]=[];
 const block=nativeFallbackChainV1({directory:"/h/.cache/semio/native-fallback/0123456789ab",home:"/h",workspace:"/w",environment:{},frame:{SEMIO_UNIT_CACHE_SNAPSHOT_ROOT:"/s"},wrap:(input=>{seen.push(input as never);return wrapped(input);}) as never});
 expect(seen[0]).toMatchObject({cacheRoot:"/h/.cache/semio/native-fallback/u",lane:"n",laneRoot:"/h/.cache/semio/native-fallback/0123456789ab/l",compiler:"rustc",focus:[],workspaceRoot:"/w",features:{buildScripts:true}});
 expect(block).toMatchObject({RUSTC_WRAPPER:"/w/shim",SEMIO_UNIT_CACHE_SNAPSHOT_ROOT:"/s",CARGO_BUILD_JOBS:String(schema.definitions.Protocol.const.chain.jobs)});
 expect(nativeFallbackChainRefusalV1(block)).toBeUndefined();
 expect(nativeFallbackChainRefusalV1({})).toBeUndefined();
});

test("Cargo's parallelism follows the idle worker slots of the fleet, bounded, and the chain carries it",()=>{
 expect(rows.jobs.floor).toBe(schema.definitions.Protocol.const.chain.jobs);
 expect(rows.jobs.maximum).toBe(schema.definitions.Protocol.const.chain.jobsMaximum);
 for(const row of rows.jobs.cases)expect(nativeFallbackJobsV1(row.idle,row.cores),row.name).toBe(row.jobs);
 expect(nativeFallbackChainV1({directory:"/d",home:"/h",environment:{},jobs:50,wrap:wrapped as never}).CARGO_BUILD_JOBS).toBe("50");
});

test("the jobserver is a named fifo that every process reaches by path",()=>{
 for(const row of rows.jobserver)expect(nativeFallbackJobserverV1(row.path)).toEqual(row.variables);
 const pool=privatePoolV1(3);
 try{expect(pool).toBeDefined();expect(Bun.spawnSync(["test","-p",pool!.path]).exitCode).toBe(0);}finally{pool?.release();}
});

test("a wrapper that cannot be sealed leaves the build plain and is said in both languages",()=>{
 const refused=nativeFallbackChainV1({directory:"/d",home:"/h",environment:{},wrap:(()=>({RUSTC_WRAPPER:"",SEMIO_UNIT_CACHE:"off",SEMIO_UNIT_CACHE_REFUSAL:"seal failed"})) as never});
 expect(refused.RUSTC_WRAPPER).toBe("");
 expect(refused.CARGO_BUILD_JOBS).toBeUndefined();
 expect(nativeFallbackChainRefusalV1(refused)).toBe("seal failed");
 expect(nativeFallbackChainRefusalV1({SEMIO_UNIT_CACHE:"off"})).toContain(schema.definitions.Protocol.const.chain.refusedNotice.de);
});

test("a real cargo build through the chain serves the second build from the cache and agrees with plain rustc",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"nf-chain-"))),home=join(root,"home"),checkout=join(root,"ws");
 try{
  mkdirSync(join(checkout,"src"),{recursive:true});mkdirSync(join(home,".cache"),{recursive:true});
  for(const name of["one","two"]){mkdirSync(join(checkout,name,"src"),{recursive:true});writeFileSync(join(checkout,name,"Cargo.toml"),`[package]\nname = "${name}"\nversion = "0.1.0"\nedition = "2021"\n`);writeFileSync(join(checkout,name,"src","lib.rs"),`pub fn value() -> u32 { ${name==="one"?6:7} }\n`);}
  writeFileSync(join(checkout,"Cargo.toml"),'[package]\nname = "app"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\none = { path = "one" }\ntwo = { path = "two" }\n[workspace]\n');
  writeFileSync(join(checkout,"rust-toolchain.toml"),readFileSync(new URL("../../../../../../../../../../rust-toolchain.toml",import.meta.url),"utf8"));
  writeFileSync(join(checkout,"src","main.rs"),'fn main() { println!("{}", one::value() * two::value()); }\n');
  const environment={...process.env,SEMIO_UNIT_CACHE_REMOTE:"off",SEMIO_OFFLOAD:"never",CARGO_INCREMENTAL:"0",CARGO_TERM_COLOR:"never"} as Record<string,string|undefined>;
  for(const key of Object.keys(environment))if(key.startsWith("SEMIO_REMOTE_CACHE_")||key==="SEMIO_WORKSPACE_ROOT"||key==="SEMIO_UNIT_CACHE_WORKSPACE_ROOT"||key==="RUSTC_WRAPPER"||key==="CARGO_MAKEFLAGS"||key==="MAKEFLAGS")delete environment[key];
  const build=(label:string,chained:boolean)=>{
   const directory=join(root,"d-"+label),pool=chained?privatePoolV1(3):undefined,env={...environment,...nativeFallbackEnvironmentV1({},directory),...chained?{...nativeFallbackChainV1({directory,home,environment}),...nativeFallbackJobserverV1(pool!.path),CARGO_BUILD_JOBS:"4"}:{}};
   const run=spawnSync("cargo",[...nativeFallbackArgumentsV1(join(checkout,"Cargo.toml")).filter(argument=>argument!=="--locked")],{cwd:checkout,env:env as NodeJS.ProcessEnv,encoding:"utf8"});
   pool?.release();
   expect(run.status,run.stderr.slice(-600)).toBe(0);
   const program=spawnSync(join(directory,"t","release","app"),{encoding:"utf8"});
   return program.stdout.trim();
  };
  const cache=nativeFallbackCacheRootV1(home);
  expect(build("one",true)).toBe("42");
  const outcomes=(crate:string)=>readLookupsV1(cache).filter(row=>row.crate===crate).map(row=>row.outcome).sort();
  for(const crate of["one","two","app"])expect(outcomes(crate),crate).toEqual(["miss"]);
  expect(build("two",true)).toBe("42");
  for(const crate of["one","two","app"])expect(outcomes(crate),crate).toEqual(["local-hit","miss"]);
  expect(build("plain",false),"plain rustc builds the same program").toBe("42");
 }finally{rmSync(root,{recursive:true,force:true});}
},300000);

test("the install build runs against the closed workspace of its crate with a broken and a missing member beside it, and its units are the very cache entries of the whole workspace",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"nf-closed-"))),home=join(root,"home"),checkout=join(root,"ws");
 try{
  mkdirSync(join(home,".cache"),{recursive:true});
  const crate=(name:string,body:string,dependencies="")=>{mkdirSync(join(checkout,"crates",name,"src"),{recursive:true});writeFileSync(join(checkout,"crates",name,"Cargo.toml"),`[package]\nname = "${name}"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\n${dependencies}\n`);writeFileSync(join(checkout,"crates",name,"src",name==="app"?"main.rs":"lib.rs"),body);};
  crate("one","pub fn value() -> u32 { 6 }\n");crate("two","pub fn value() -> u32 { 7 }\n");crate("beside","pub fn value() -> u32 { 1 }\n");
  crate("app",'fn main() { println!("{}", one::value() * two::value()); }\n','one = { path = "../one" }\ntwo = { path = "../two" }');
  writeFileSync(join(checkout,"Cargo.toml"),'[workspace]\nresolver = "2"\nmembers = ["crates/*"]\n');
  writeFileSync(join(checkout,"rust-toolchain.toml"),readFileSync(new URL("../../../../../../../../../../rust-toolchain.toml",import.meta.url),"utf8"));
  const environment={...process.env,SEMIO_UNIT_CACHE_REMOTE:"off",SEMIO_OFFLOAD:"never",CARGO_INCREMENTAL:"0",CARGO_TERM_COLOR:"never"} as Record<string,string|undefined>;
  for(const key of Object.keys(environment))if(key.startsWith("SEMIO_REMOTE_CACHE_")||key==="SEMIO_WORKSPACE_ROOT"||key==="SEMIO_UNIT_CACHE_WORKSPACE_ROOT"||key==="RUSTC_WRAPPER"||key==="CARGO_MAKEFLAGS"||key==="MAKEFLAGS")delete environment[key];
  const lock=spawnSync("cargo",["generate-lockfile","--offline"],{cwd:checkout,env:environment as NodeJS.ProcessEnv,encoding:"utf8"});expect(lock.status,lock.stderr).toBe(0);
  const manifest=join(checkout,"crates","app","Cargo.toml"),closed=closeCargoInvocationV1({root:checkout,cwd:checkout,args:nativeFallbackArgumentsV1(manifest),directory:join(root,"closed")});
  expect(closed.kind).toBe("closed");if(closed.kind!=="closed")return;
  expect(closed.workspace.members).toEqual(["crates/app","crates/one","crates/two"]);
  const build=(label:string,args:readonly string[])=>{
   const directory=join(root,"d-"+label),pool=privatePoolV1(3)!,env={...environment,...nativeFallbackEnvironmentV1({},directory),...nativeFallbackChainV1({directory,home,environment}),...nativeFallbackJobserverV1(pool.path),CARGO_BUILD_JOBS:"4"};
   const run=spawnSync("cargo",[...args],{cwd:checkout,env:env as NodeJS.ProcessEnv,encoding:"utf8"});pool.release();
   expect(run.status,run.stderr.slice(-600)).toBe(0);
   return spawnSync(join(directory,"t","release","app"),{encoding:"utf8"}).stdout.trim();
  };
  const cache=nativeFallbackCacheRootV1(home),outcomes=(name:string)=>readLookupsV1(cache).filter(row=>row.crate===name).map(row=>row.outcome).sort();
  expect(build("closed",closed.args)).toBe("42");
  for(const name of["one","two","app"])expect(outcomes(name),name).toEqual(["miss"]);
  expect(build("whole",nativeFallbackArgumentsV1(manifest))).toBe("42");
  for(const name of["one","two","app"])expect(outcomes(name),name).toEqual(["local-hit","miss"]);
  writeFileSync(join(checkout,"crates","beside","Cargo.toml"),"this is = not [toml\n");writeFileSync(join(checkout,"Cargo.toml"),'[workspace]\nresolver = "2"\nmembers = ["crates/*", "missing/member"]\n');
  const again=closeCargoInvocationV1({root:checkout,cwd:checkout,args:nativeFallbackArgumentsV1(manifest),directory:join(root,"closed")});
  expect(again.kind).toBe("closed");if(again.kind!=="closed")return;
  expect(build("after",again.args)).toBe("42");
  for(const name of["one","two","app"])expect(outcomes(name),name).toEqual(["local-hit","local-hit","miss"]);
  expect(spawnSync("cargo",[...nativeFallbackArgumentsV1(manifest)],{cwd:checkout,env:{...environment,CARGO_TARGET_DIR:join(root,"t-refused")} as NodeJS.ProcessEnv,encoding:"utf8"}).status).not.toBe(0);
 }finally{rmSync(root,{recursive:true,force:true});}
},300000);
