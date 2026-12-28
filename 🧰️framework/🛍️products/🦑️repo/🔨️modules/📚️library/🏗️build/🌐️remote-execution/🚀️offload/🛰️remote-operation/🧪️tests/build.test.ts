/** 🏗️ Contract: the fleet operation `cargo build` is declared by the catalogue (a subcommand next to `cargo check`), refuses what it does not declare, builds the command line of `repo cargo build` from typed arguments, keeps the output folder on the requester, pins the manifest and lock of the workspace, and a worker answers the `.wasm` files of the named packages as digests of the content store.
 * @see ../📦️artifacts/🟦️.ts */
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{expect,test}from"bun:test";
import type{RemoteExecutionContentV1}from"../../../🗄️content/🟦️.ts";
import{remoteRunArgumentsV1,runFleetRunCliV1}from"../⌨️command/🟦️.ts";
import{remoteOperationProblemV1,remoteOperationTableV1,resolveRemoteOperationV1}from"../📐️policy/🟦️.ts";
import{createRemoteOperationsV1,standaloneCarriedCutV1}from"../👷️worker/🟦️.ts";

import { remoteClosureWorkspaceV1 } from "../📌️pins/🧮️closure/🟦️.ts";

const table=remoteOperationTableV1(),cut={"g1-m01":{segment:2,bytes:50}},signal=new AbortController().signal;
const arguments_={configuration:"release",target:"wasm32-wasip2",packages:"semio-a-component,semio-b-component",workspace:["ws/leaf"]};
const request=(operation:Record<string,unknown>={})=>({version:1 as const,kind:"operation" as const,nonce:"2".repeat(32),operation:{id:"cargo build",arguments:arguments_,...operation},target:{kind:"worker" as const,name:"g1-m04"},cut,language:"en" as const,budget:{seconds:600,memoryMegabytes:6144}});
const worker=(extra:object={})=>createRemoteOperationsV1({root:"/checkout",replica:{origin:"g1-m04",cut:async()=>cut,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},repo:"/bin/repo",environment:{PATH:"/bin"},capabilities:["cargo"],available:async()=>20000,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{},now:(()=>{let at=0;return()=>at+=1;})(),directory:"/nonexistent-remote-operations",...extra});

test("the catalogue declares cargo check and cargo build as two remote operations of one operation",()=>{
 expect(table.get("cargo check")?.spec.capability).toBe("cargo");
 const row=table.get("cargo build")!;
 expect(row.prefix).toEqual(["cargo","build"]);
 expect(row.spec.arguments.map(item=>item.kind)).toEqual(["choice","choice","token","output","paths"]);
 expect(row.spec.memoryMegabytes).toBe(2048);
});

test("the command line of a build is built from typed arguments and the output folder never leaves the requester",()=>{
 const resolved=resolveRemoteOperationV1(table,"cargo build",{...arguments_,output:"/somewhere/out"});
 expect(resolved.ok&&resolved.argv).toEqual(["cargo","build","--configuration=release","--target=wasm32-wasip2","--packages=semio-a-component,semio-b-component","--","ws/leaf"]);
 for(const [name,value] of Object.entries({configuration:"debug",target:"x86_64-unknown-linux-gnu",packages:"a;rm",workspace:["../x"],output:["a"]}))expect(resolveRemoteOperationV1(table,"cargo build",{...arguments_,[name]:value}).ok,name).toBe(false);
 expect(resolveRemoteOperationV1(table,"cargo build",{...arguments_,extra:true}).ok).toBe(false);
});

test("the command line of the fleet reads the build and its output folder",()=>{
 const parsed=remoteRunArgumentsV1(["run","--on=any","cargo","build","--configuration=release","--target=wasm32-wasip2","--packages=semio-a-component","--output=/tmp/o","ws/leaf"]);
 expect(parsed.id).toBe("cargo build");
 expect(parsed.arguments).toEqual({configuration:"release",target:"wasm32-wasip2",packages:"semio-a-component",output:"/tmp/o",workspace:["ws/leaf"]});
 expect(parsed.target).toMatchObject({kind:"any",capability:"cargo"});
});

test("a worker refuses a request that carries an output folder and runs `repo cargo build` for one that does not",async()=>{
 const refused=await worker().begin(request({arguments:{...arguments_,output:"/x"}}) as never,signal);
 expect(refused).toMatchObject({kind:"fail"});
 const run=await worker().begin(request() as never,signal);
 expect(run.kind).toBe("run");
 if(run.kind==="run")expect(run.argv).toEqual(["/bin/repo","cargo","build","--configuration=release","--target=wasm32-wasip2","--packages=semio-a-component,semio-b-component","--","ws/leaf"]);
});

test("only a validated standalone carried Cargo request may skip an empty live checkout cut",async()=>{
 const cases=JSON.parse(readFileSync(new URL("./🪆️fixtures/standalone-carried-admission.json",import.meta.url),"utf8")) as readonly Readonly<{id:string;carriedSource:boolean;cut:Record<string,unknown>;overlay?:unknown;pins?:unknown;closure?:unknown;expected:boolean}>[];
 const carried={version:1 as const,manifest:"a".repeat(64),bytes:1,files:1};
 for(const row of cases){
  const candidate={operation:{id:row.id,arguments:{}},carriedSource:row.carriedSource?carried:undefined,cut:row.cut,...row.overlay===undefined?{}:{overlay:row.overlay},...row.pins===undefined?{}:{pins:row.pins},...row.closure===undefined?{}:{closure:row.closure}};
  expect(standaloneCarriedCutV1(candidate as never),JSON.stringify(row)).toBe(row.expected);
 }
 const replica={origin:"g1-m04",cut:async()=>undefined,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>undefined};
 let artifactChecks=0;
 const noStore=createRemoteOperationsV1({root:"/checkout",replica,repo:"/bin/repo",environment:{PATH:"/bin"},capabilities:["cargo"],available:async()=>20000,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{},directory:"/nonexistent-remote-operations",artifacts:async()=>{artifactChecks++;return undefined;}});
 const detached=await noStore.begin({...request({id:"cargo carried",arguments:{action:"build",configuration:"prototype",target:"wasm32-wasip2",packages:"semio-a-component",workspace:["."]}}),cut:{},carriedSource:carried} as never,signal);
 expect(detached).toMatchObject({kind:"refuse",reason:"not-ready"});
 expect(artifactChecks).toBe(1);
 const liveCut=await noStore.begin({...request({id:"cargo carried",arguments:{action:"build",configuration:"prototype",target:"wasm32-wasip2",packages:"semio-a-component",workspace:["."]}}),cut,carriedSource:carried} as never,signal);
 expect(liveCut).toMatchObject({kind:"refuse",reason:"replica-behind"});
 const ordinary=await noStore.begin({...request({id:"cargo build"}),cut:{}} as never,signal);
 expect(ordinary).toMatchObject({kind:"refuse",reason:"replica-behind"});
});

const report=(files:Record<string,string[]>)=>Object.entries(files).map(([name,filenames])=>JSON.stringify({reason:"compiler-artifact",package_id:`path+file:///r/${name}#${name}@0.1.0`,filenames})).join("\n");

test("a fleet operation's run says that it is on a worker, so the test ban list holds there",async()=>{
 const run=await worker().begin(request() as never,signal);
 expect(run.kind==="run"?run.env.SEMIO_TEST_PLACE:undefined).toBe("worker");
});

test("a finished build answers the wasm files of the named packages as digests of the content store, a build without one fails with the artifact fault",async()=>{
 const staging=mkdtempSync(join(tmpdir(),"semio-build-"));
 try{
  const bytes=new TextEncoder().encode("\0asm component"),file=join(staging,"semio_a_component.wasm");writeFileSync(file,bytes);
  const blobs=new Map<string,Uint8Array>(),content={write:async(_i:string,digest:{hash:string},source:Uint8Array)=>{blobs.set(digest.hash,source);}} as unknown as RemoteExecutionContentV1;
  const run=await worker({artifacts:async()=>({content,instance:"i"})}).begin(request() as never,signal);
  if(run.kind!=="run")throw Error("run expected");
  const done=await run.finish({exitCode:0,stdout:new TextEncoder().encode(report({"semio-a-component":[file],"serde":[join(staging,"libserde.rlib")]})),stderr:new Uint8Array()});
  const answer=JSON.parse(new TextDecoder().decode(done.stdout));
  const sha=createHash("sha256").update(bytes).digest("hex");
  expect(done.exitCode).toBe(0);
  expect(answer.artifacts).toEqual([{path:"wasm32-wasip2/release/semio_a_component.wasm",sha256:sha,bytes:bytes.length}]);
  expect(blobs.has(sha)).toBe(true);
  expect(remoteOperationProblemV1("Result",answer)).toBeUndefined();
  const bare=await(await worker({artifacts:async()=>({content,instance:"i"})}).begin(request() as never,signal) as {finish:Function}).finish({exitCode:0,stdout:new TextEncoder().encode(report({serde:["libserde.rlib"]})),stderr:new Uint8Array()});
  expect(bare.exitCode).toBe(1);
  expect(JSON.parse(new TextDecoder().decode(bare.stdout)).fault.code).toBe("artifact");
  const nostore=await(await worker().begin(request() as never,signal) as {finish:Function}).finish({exitCode:0,stdout:new TextEncoder().encode(report({"semio-a-component":[file]})),stderr:new Uint8Array()});
  expect(JSON.parse(new TextDecoder().decode(nostore.stdout)).fault.code).toBe("artifact");
  const failed=await run.finish({exitCode:101,stdout:new Uint8Array(),stderr:new TextEncoder().encode("error[E0432]")});
  expect(JSON.parse(new TextDecoder().decode(failed.stdout))).toMatchObject({status:"failed",fault:{code:"failed"}});
 }finally{rmSync(staging,{recursive:true,force:true});}
});


test("fleet build downloads artifacts to the requester output without shipping its path",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-build-cli-")),workspace=join(root,"ws","leaf"),output=join(root,"local-output");mkdirSync(workspace,{recursive:true});writeFileSync(join(workspace,"Cargo.toml"),"[workspace]\n");writeFileSync(join(workspace,"Cargo.lock"),"version = 4\n");
 let wire:any,received:string|undefined;const artifact={path:"wasm32-wasip2/release/a.wasm",sha256:"a".repeat(64),bytes:1},content={} as RemoteExecutionContentV1;
 const own={scratch:root,registry:join(root,"registry"),progress:()=>{},ports:{replica:{origin:"requester",cut:async()=>cut,ready:async()=>({ready:true,detail:"ready"}),digest:()=>"cut"},candidates:async()=>[{origin:"g1-m04"}],fleetWorkers:async()=>({own:"requester",workers:[{origin:"g1-m04",properties:[{name:"OSFamily",value:"linux"},{name:"Arch",value:"amd64"}],concurrency:1,running:0,draining:false}]}),openSession:async()=>({endpoint:"http://fixture.invalid",content,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),lock:async()=>"current" as const,ship:async({spec}:any)=>{wire=JSON.parse((await import("node:fs")).readFileSync(spec.files.values().next().value,"utf8"));return{digest:{hash:"a",size_bytes:1},files:1,bytes:1,uploaded:1,repair:async()=>{},release:async()=>{}}},execute:async()=>({kind:"done" as const,actionResult:{},cached:false,origin:"g1-m04"}),read:async()=>({directory:new Map(),files:new Map(),exitCode:0,stderr:Buffer.alloc(0),stdout:Buffer.from(JSON.stringify({version:1,kind:"operation",origin:"g1-m04",operation:"cargo build",status:"done",exitCode:0,seconds:1,tail:{stdout:"",stderr:""},artifacts:[artifact]}))}),fetchArtifacts:async(input:any)=>{received=input.output;return[join(input.output,artifact.path)];}}};
 try{const lines:string[]=[];expect(await runFleetRunCliV1(root,["run","--on=g1-m04","cargo","build","--configuration=release","--target=wasm32-wasip2","--packages=semio-a-component","--output="+output,"ws/leaf"],{SEMIO_LANGUAGE:"en"},line=>lines.push(line),own as never)).toBe(0);expect(received).toBe(output);expect(wire.operation.arguments).not.toHaveProperty("output");}finally{rmSync(root,{recursive:true,force:true});}
});


test("the fleet cargo route accepts the checkout root without treating it as a file operand", () => {
  const operation = { configuration: "prototype", target: "wasm32-unknown-unknown", packages: "semio-renderer-wgpu-component", workspace: ["."] };
  const decoded = resolveRemoteOperationV1(table, "cargo build", operation);
  expect(decoded.ok).toBe(true);
  if (!decoded.ok) throw Error(decoded.fault.en);
  expect(decoded.argv.at(-1)).toBe(".");
  expect(remoteClosureWorkspaceV1("cargo build", operation)).toBe(".");
  expect(resolveRemoteOperationV1(table, "test-file", { paths: ["."] }).ok).toBe(false);
  expect(resolveRemoteOperationV1(table, "cargo build", { ...operation, workspace: ["src/.."] }).ok).toBe(false);
});
