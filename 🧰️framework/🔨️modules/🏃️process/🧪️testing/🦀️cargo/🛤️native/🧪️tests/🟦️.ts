import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {delimiter,join} from "node:path";
import {fileURLToPath} from "node:url";
import {SCRIPT_PROVIDERS_ENV,SCRIPT_PROVIDER_ROOT_V1,writeScriptProviderMapV1} from "../../../../🔌️providers/🟦️.ts";
import {renderCargoProfileConfigurationV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts";
import {rustupHostTripleV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/🖥️host/🟦️.ts";
import {runNativeCargoLintV1} from "../🟦️.ts";
import {CARGO_TOOL_IDS_V1,nativeToolBinaryDirectoryV1,toolchainHostV1,toolchainRootsV1} from "../../../../🏗️build/🧰️toolchains/🟦️.ts";
import {NATIVE_CARGO_COMMAND_V1,NATIVE_CARGO_PRIVATE_CALLER_VARIABLES_V1,nativeCargoArgumentsV1,nativeCargoEnvironmentV1,NATIVE_CARGO_CONTRACT_PIN_VARIABLE_V1,NATIVE_CARGO_CONTRACT_PIN_V1,captureNativeCargoWordsV1,holdNativeCargoWordsV1,runNativeCargoTestsV1,runNativeCargoWordsV1} from "../🟦️.ts";
import corpus from "./🔣️.json" with {type:"json"};

const schema=JSON.parse(readFileSync(fileURLToPath(new URL("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🎚️test-policy/🧬️schema/testPolicy.json",import.meta.url)),"utf8")).definitions.Cli.const;

test("the command words equal the native schema testPolicy.json",()=>{
 expect(NATIVE_CARGO_COMMAND_V1.command).toBe(schema.command);
 expect([...NATIVE_CARGO_COMMAND_V1.verbs]).toEqual(schema.verbs);
 expect(NATIVE_CARGO_COMMAND_V1.delimiter).toBe(schema.delimiter);
 for(const [key,flag] of Object.entries(NATIVE_CARGO_COMMAND_V1.options))expect(schema.options[key]).toBe(flag);
});

test("every call shape produces the recorded command line",()=>{
 for(const row of corpus.shapes){
  const {remaining,request}=row as {remaining?:number;request:Record<string,unknown>};
  const words=nativeCargoArgumentsV1(row.verb as "test"|"lint",{...request,...remaining===undefined?{}:{remainingMilliseconds:()=>remaining}} as never,{});
  expect([...words],row.name).toEqual(row.arguments);
 }
});

test("a fake repo binary receives the words, the working directory and the environment, and its status is the verdict",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"native-cargo-"));
 try{
  const log=join(directory,"log.json"),binary=join(directory,"repo");
  writeFileSync(binary,`#!/bin/sh\nprintf '%s\\n' "$PWD" "$FIXTURE_MARK" "$@" > "${log}"\nexit "$FIXTURE_STATUS"\n`);chmodSync(binary,0o755);
  const environment={SEMIO_REPO_BINARY:binary,FIXTURE_MARK:"marked",FIXTURE_STATUS:"0"};
  await runNativeCargoWordsV1("cargo:test",nativeCargoArgumentsV1("test",{manifestPath:join(directory,"Cargo.toml"),packages:["p"],cwd:directory,extraArgs:["--lib"],environment},{}),directory,environment);
  const lines=readFileSync(log,"utf8").trimEnd().split("\n");
  expect(lines.slice(2)).toEqual(["cargo","test","--packages","p","--manifest-path",join(directory,"Cargo.toml"),"--cwd",directory,"--","--lib"]);
  expect(lines[1]).toBe("marked");
  await expect(runNativeCargoWordsV1("cargo:test",["cargo","test"],directory,{...environment,FIXTURE_STATUS:"7"})).rejects.toMatchObject({outcome:{status:7,signal:null}});
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a captured command returns both streams and its status, and a flood stops the child",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"native-cargo-capture-"));
 try{
  const binary=join(directory,"repo");
  writeFileSync(binary,`#!/bin/sh\nprintf 'out:%s\\n' "$@"\nprintf 'err\\n' >&2\nif [ "$FIXTURE_FLOOD" = 1 ]; then while true; do printf 'flood\\n'; done; fi\nexit "$FIXTURE_STATUS"\n`);chmodSync(binary,0o755);
  const environment={SEMIO_REPO_BINARY:binary,FIXTURE_STATUS:"3"},limits={maximumBytes:4096,maximumLines:64};
  expect(await captureNativeCargoWordsV1(["cargo","--","run"],directory,environment,{limits})).toEqual({status:3,signal:null,stdout:"out:cargo\nout:--\nout:run\n",stderr:"err\n"});
  await expect(captureNativeCargoWordsV1(["cargo"],directory,{...environment,FIXTURE_FLOOD:"1"},{limits})).rejects.toThrow("cargo-output-exceeds-its-closed-boundary");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a missing native launcher preserves the spawn error across every Cargo route",async()=>{
 const workspace=mkdtempSync(join(tmpdir(),"native-cargo-missing-"));
 try{
  const binary=join(workspace,"missing-repo"),environment={SEMIO_REPO_BINARY:binary,SEMIO_WORKSPACE_ROOT:workspace},limits={maximumBytes:4096,maximumLines:64};
  let consumed=0;
  for(const run of [
   ()=>runNativeCargoWordsV1("cargo:test",["cargo","test"],workspace,environment),
   ()=>captureNativeCargoWordsV1(["cargo","test"],workspace,environment,{limits}),
   ()=>holdNativeCargoWordsV1(["cargo","test"],workspace,environment,{limits,consume:async()=>{consumed++;}}),
   ()=>holdNativeCargoWordsV1(["cargo","test"],workspace,environment,{limits,hostStream:"missing",consume:async()=>{consumed++;}}),
  ])await expect(run()).rejects.toMatchObject({code:"ENOENT",path:binary});
  await new Promise(resolve=>setTimeout(resolve,25));
  expect(consumed).toBe(0);
 }finally{rmSync(workspace,{recursive:true,force:true});}
});

test("every recorded environment reaches the native child without private caller variables",()=>{
 for(const row of corpus.environments)expect(nativeCargoEnvironmentV1(row.parent,Object.fromEntries(Object.entries(row.request).map(([name,value])=>[name,value??undefined]))),row.name).toEqual(Object.fromEntries(Object.entries(row.child).map(([name,value])=>[name,value==="$contract"?NATIVE_CARGO_CONTRACT_PIN_V1:value])));
});

test("the private caller variables equal the ones the native ingress refuses",()=>{
 const admission=readFileSync(fileURLToPath(new URL("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🦀️.rs",import.meta.url)),"utf8");
 const refused=/\[("SEMIO_SCRIPT_PROCESS_INVOCATION"[^\]]*)\]/u.exec(admission)?.[1]?.match(/"([A-Z_]+)"/gu)?.map(name=>name.slice(1,-1));
 expect(refused).toEqual([...NATIVE_CARGO_PRIVATE_CALLER_VARIABLES_V1]);
});

test("the provisioned pinned Cargo tools lead the PATH of the native child, the unprovisioned add nothing",()=>{
 const host=toolchainHostV1();
 for(const row of corpus.pinnedTools){
  const workspace=mkdtempSync(join(tmpdir(),"native-cargo-pins-"));
  try{
   const root=toolchainRootsV1(workspace).tools,directory=(tool:string)=>nativeToolBinaryDirectoryV1(tool as never,host,root);
   for(const tool of row.provisioned)mkdirSync(directory(tool),{recursive:true});
   const child=nativeCargoEnvironmentV1({PATH:row.parentPath},{},workspace);
   expect(child.PATH,row.name).toBe([...row.leading.map(directory),row.parentPath].join(delimiter));
   expect<readonly string[]>(CARGO_TOOL_IDS_V1.filter(tool=>row.leading.includes(tool)),row.name).toEqual(row.leading);
  }finally{rmSync(workspace,{recursive:true,force:true});}
 }
});

test("a fake repo binary sees the pinned Cargo test runner on its PATH inside a workspace that provisioned it",async()=>{
 const workspace=mkdtempSync(join(tmpdir(),"native-cargo-runner-"));
 try{
  const host=toolchainHostV1(),pinned=nativeToolBinaryDirectoryV1("cargo-nextest",host,toolchainRootsV1(workspace).tools),log=join(workspace,"path.txt"),binary=join(workspace,"repo");
  mkdirSync(pinned,{recursive:true});
  writeFileSync(binary,`#!/bin/sh\nprintf '%s' "$PATH" > "${log}"\n`);chmodSync(binary,0o755);
  await runNativeCargoWordsV1("cargo:test",["cargo","test"],workspace,{SEMIO_REPO_BINARY:binary,SEMIO_WORKSPACE_ROOT:workspace,PATH:"/usr/bin:/bin"});
  expect(readFileSync(log,"utf8").split(delimiter)[0]).toBe(pinned);
 }finally{rmSync(workspace,{recursive:true,force:true});}
});

const providers=()=>({[SCRIPT_PROVIDERS_ENV]:writeScriptProviderMapV1({"cargo-admission":join(SCRIPT_PROVIDER_ROOT_V1,"🧰️framework","🛍️products","🦑️repo","🔨️modules","📚️library","🏃️process","🦀️cargo","🔌️provider","🟦️.ts")},SCRIPT_PROVIDER_ROOT_V1)});

test("native Cargo tests and lints receive the rendered profile selectors of the original mode before the delimiter",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"native-cargo-profile-"));
 try{
  for(const row of corpus.profiles){
   const log=join(directory,"log.txt"),binary=join(directory,"repo"),manifest=join(SCRIPT_PROVIDER_ROOT_V1,row.manifest);
   writeFileSync(binary,`#!/bin/sh\nprintf '%s\\n' "$@" > "${log}"\n`);chmodSync(binary,0o755);
   const environment={SEMIO_REPO_BINARY:binary,SEMIO_WORKSPACE_ROOT:SCRIPT_PROVIDER_ROOT_V1,SEMIO_BUILD_MODE:row.mode,...providers()},request={manifestPath:manifest,packages:["semio-framework-actor"],cwd:join(manifest,".."),extraArgs:row.extraArgs,environment};
   await (row.verb==="test"?runNativeCargoTestsV1:runNativeCargoLintV1)(request);
   const words=readFileSync(log,"utf8").trimEnd().split("\n"),selectors=renderCargoProfileConfigurationV1({version:1,mode:row.mode as "prototype",target:rustupHostTripleV1(process.platform,process.arch),producer:"artifact",operation:row.operation as "test"},"🧰️framework/Cargo.toml","repository").selectors;
   const expected=[...row.headBefore,...selectors.flatMap(value=>["--config",value]),...row.tail??[]];
   expect(words.slice(words.indexOf("--")+1),row.name).toEqual(expected);
  }
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("every nested native cargo child carries the digest of the launcher contract of this run, equal to the digest of the file by an independent hash",()=>{
 const contract=fileURLToPath(new URL("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/🧬️schema/🔣️.json",import.meta.url));
 const oracle=spawnSync("python3",["-I","-c","import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],'rb').read()).hexdigest())",contract],{encoding:"utf8"}).stdout.trim();
 const first=nativeCargoEnvironmentV1({PATH:"/usr/bin"},{}),second=nativeCargoEnvironmentV1({PATH:"/usr/bin",[NATIVE_CARGO_CONTRACT_PIN_VARIABLE_V1]:"forged"},{});
 expect(first[NATIVE_CARGO_CONTRACT_PIN_VARIABLE_V1]).toBe(NATIVE_CARGO_CONTRACT_PIN_V1);
 expect(second[NATIVE_CARGO_CONTRACT_PIN_VARIABLE_V1]).toBe(NATIVE_CARGO_CONTRACT_PIN_V1);
 expect(NATIVE_CARGO_CONTRACT_PIN_V1).toBe(oracle);
});

test("held host capture retains its artifact across a flood and keeps default overflow refusal",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"native-cargo-host-stream-"));
 try{
  const binary=join(directory,"repo");
  writeFileSync(binary,`#!/bin/sh\ni=0\nwhile [ $i -lt 100 ]; do printf '%s\\n' '{"reason":"compiler-artifact","target":{"name":"dependency","kind":["lib"]}}'; i=$((i+1)); done\nprintf '%s\\n' '{"reason":"compiler-artifact","manifest_path":"/source/Cargo.toml","target":{"name":"host","kind":["bin"]},"executable":"/target/host"}'\nprintf '%s\\n' '{"reason":"semio-cargo-held","status":0,"version":1,"store":"/target","target":null,"build":null,"temporary":null,"lane":null,"capture":null}'\ncat >/dev/null\n`);chmodSync(binary,0o755);
  const environment={SEMIO_REPO_BINARY:binary},limits={maximumBytes:1024,maximumLines:1000};
  const result=await holdNativeCargoWordsV1(["cargo"],directory,environment,{limits,hostStream:"/source/Cargo.toml",consume:async value=>value});
  expect(result.held?.status).toBe(0);expect(JSON.parse(result.stdout).executable).toBe("/target/host");
  await expect(holdNativeCargoWordsV1(["cargo"],directory,environment,{limits,consume:async value=>value})).rejects.toThrow("cargo-output-exceeds-its-closed-boundary");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
