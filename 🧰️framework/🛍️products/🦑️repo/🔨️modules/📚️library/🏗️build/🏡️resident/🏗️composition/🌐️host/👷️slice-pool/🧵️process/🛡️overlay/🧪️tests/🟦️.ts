import{expect,test}from"bun:test";
import{mkdtempSync,mkdirSync,rmSync,realpathSync,writeFileSync,existsSync,readdirSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fork,type Serializable}from"node:child_process";
import{fileURLToPath}from"node:url";
import{createBuildBootstrapCapabilitiesV1}from"../../../../../../../📥️caller/📤️child/🟦️.ts";
import Ajv from"ajv";
import{createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{readHostCapacityPolicyV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import{runIndependentCapacityWorkerV1}from"../../../🤝️capacity/🚀️independent/🟦️.ts";
import{hostImplementationV1}from"../../../../../../../🧭️invocation/🛰️plan/🟦️.ts";
import{createIssuedOverlayWorkerV1}from"../🟦️.ts";
import{createProcessWorkerV1}from"../../🟨️.mjs";
import schema from"../🧬️schema/🔣️.json" with{type:"json"};
import fixture from"./🔣️.json" with{type:"json"};
import buildPolicy from"../../../../../../../🔣️policy.json" with{type:"json"};
const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0}}),sample=async()=>({host:{version:1 as const,atMs:Date.now(),platform:process.platform==="darwin"?"darwin" as const:process.platform==="win32"?"win32" as const:"linux" as const,cores:10,totalMegabytes:32768,availableMegabytes:30000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:800,openFilesMaximum:245760,attachedImages:null},swappedOutMegabytes:0});
const generated=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(generated,{recursive:true});

test("issued worker transport preserves Original and rejects nonselected or mismatched bindings",async()=>{
 const root=mkdtempSync(join(realpathSync(generated),"overlay-transport-"));writeFileSync(join(root,"package.json"),"{}");writeFileSync(join(root,"📋️project.json"),"{}");const environment={...process.env,LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:join(root,"capacity")},mode={version:1 as const,kind:"overlay-only" as const,backend:fixture.tool,implementation:hostImplementationV1(root,environment)},url=new URL("./👷️child.ts",import.meta.url);
 try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:fixture.owner,maximumElapsedMilliseconds:0},{marker:"original"},Date.now()),async original=>{
  const phase=createIssuedResourceControlV1(original,"fixture:issued-worker",0),request={version:1 as const,root,arguments:fixture.arguments,tool:fixture.tool,readMode:mode,nonce:"a".repeat(32)};
  expect(new Ajv({strict:true}).validate(schema,request)).toBe(true);
  expect(()=>createIssuedOverlayWorkerV1(original,{...phase} as never,request,environment)).toThrow();
  expect(()=>createIssuedOverlayWorkerV1(original,phase,{...request,arguments:["graph"]},environment)).toThrow();
  expect(()=>createIssuedOverlayWorkerV1(original,phase,{...request,unexpected:true} as never,environment)).toThrow();
  expect(()=>createIssuedOverlayWorkerV1(original,phase,{...request,readMode:{...mode,implementation:"b".repeat(64)}},environment)).toThrow();
  const forged=JSON.stringify(createScriptProcessEnvelope({version:1,owner:fixture.owner,maximumElapsedMilliseconds:0},{marker:"forged"},Date.now())),childEnvironment={...environment,SEMIO_SCRIPT_PROCESS_INVOCATION:forged};
  const graph=await runIndependentCapacityWorkerV1(original,phase,{environment,policy,megabytes:fixture.memory,timeoutMilliseconds:fixture.timeout,sample,write:()=>undefined},nonce=>createIssuedOverlayWorkerV1(original,phase,{...request,nonce},childEnvironment,(_url,data,env)=>createProcessWorkerV1(url,data,env)));
  expect(graph).toEqual({owner:fixture.owner,capabilities:{marker:"original"},arguments:fixture.arguments});
  for(const bad of ["pin","fleet"])await expect(runIndependentCapacityWorkerV1(original,phase,{environment,policy,megabytes:fixture.memory,timeoutMilliseconds:fixture.timeout,sample,write:()=>undefined},nonce=>createIssuedOverlayWorkerV1(original,phase,{...request,nonce},{...environment,TEST_OVERLAY_BAD_RESULT:bad},(_url,data,env)=>createProcessWorkerV1(url,data,env)))).rejects.toThrow("ephemeral-selected-worker-result-required");
  await expect(runIndependentCapacityWorkerV1(original,phase,{environment,policy,megabytes:fixture.memory,timeoutMilliseconds:fixture.timeout,sample,write:()=>undefined},nonce=>createIssuedOverlayWorkerV1(original,phase,{...request,nonce},environment))).rejects.toThrow("Original native caller capabilities required");
  expect(!existsSync(join(root,"capacity/grants"))||readdirSync(join(root,"capacity/grants")).filter(name=>name.endsWith(".json")).length===0).toBe(true);
 });
 for(const [repositoryRoot,message] of [[root,"Original native caller capabilities required"],[join(root,"other"),"original-selected-overlay-root-required"]] as const){
  const capabilities={...fixture.service,repositoryRoot,workspaceRoot:root,directory:root};await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:fixture.owner,maximumElapsedMilliseconds:0},capabilities,Date.now()),async original=>{const phase=createIssuedResourceControlV1(original,"fixture:child-refusal",0),request={version:1 as const,root,arguments:fixture.arguments,tool:fixture.tool,readMode:mode,nonce:"a".repeat(32)};await expect(runIndependentCapacityWorkerV1(original,phase,{environment,policy,megabytes:fixture.memory,timeoutMilliseconds:fixture.timeout,sample,write:()=>undefined},nonce=>createIssuedOverlayWorkerV1(original,phase,{...request,nonce},environment))).rejects.toThrow(message);});
 }
 }finally{rmSync(root,{recursive:true,force:true});}
},120000);


test("real native Original reaches held compiler runtime before selected-toolchain refusal",async()=>{
 const root=process.cwd(),directory=mkdtempSync(join(realpathSync(generated),"overlay-native-")),environment={...process.env,SEMIO_HOST_CAPACITY_DIRECTORY:join(directory,"capacity")},args=["run","example:build"],tool="nx",mode={version:1 as const,kind:"overlay-only" as const,backend:tool,implementation:hostImplementationV1(root,environment)},capabilities=await createBuildBootstrapCapabilitiesV1(root,args,{...environment,SEMIO_BUILD_TOOL:tool});let reached=false;
 try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:overlay-native",maximumElapsedMilliseconds:0},capabilities,Date.now()),async original=>{const control=createIssuedResourceControlV1(original,"fixture:overlay-native",0),request={version:1 as const,root,arguments:args,tool,readMode:mode,nonce:"a".repeat(32)},launch=((url:URL,data:unknown,env:NodeJS.ProcessEnv)=>{const child=fork(fileURLToPath(url),[],{execPath:process.execPath,cwd:root,env:{...env,SEMIO_SLICE_REQUEST:JSON.stringify(data)},stdio:["ignore","ignore","pipe","ipc"]});let exited=false;const gone=new Promise<void>(resolve=>child.once("exit",()=>{exited=true;resolve();}));child.stderr?.on("data",bytes=>process.stderr.write(bytes));child.on("message",(message:any)=>{if(message?.type==="progress"&&message.phase==="native-runtime-ready")reached=true;});return{pid:child.pid,on:(event:string,callback:(...args:any[])=>void)=>{child.on((event==="exit"?"close":event) as any,callback);},send:(message:Serializable)=>child.connected&&child.send(message),terminate:async()=>{if(!exited)child.kill("SIGTERM");await gone;}};}) as unknown as typeof createProcessWorkerV1;
  await expect(runIndependentCapacityWorkerV1(original,control,{environment,policy,megabytes:fixture.memory,timeoutMilliseconds:fixture.timeout,sample,write:()=>undefined},nonce=>createIssuedOverlayWorkerV1(original,control,{...request,nonce},environment,launch))).rejects.toThrow("selected-overlay-native-toolchain-custody-required");expect(reached).toBe(true);const binding={version:1 as const,tooling:"a".repeat(64),snapshot:"b".repeat(64),sourceIndex:"c".repeat(64),entry:"d".repeat(64),graphCache:"e".repeat(64)},toolkit={root:directory,binding};await expect(runIndependentCapacityWorkerV1(original,control,{environment,policy,megabytes:fixture.memory,timeoutMilliseconds:fixture.timeout,sample,write:()=>undefined},nonce=>createIssuedOverlayWorkerV1(original,control,{...request,nonce,toolkit},environment,launch))).rejects.toThrow("exact-loaded-immutable-toolkit-receipt-required");
 });}finally{rmSync(directory,{recursive:true,force:true});}
},120000);
