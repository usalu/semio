import {expect, mock, test} from "bun:test";
import {mkdirSync, mkdtempSync, rmSync, writeFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {createScriptProcessEnvelope, withScriptProcessEnvelope} from "@semio-tech/process/routing";
import {readOwnedCommandChannelLineV1} from "@semio-tech/process/execution";

const root=process.cwd(), repo="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library", dev=repo+"/🎛️commands/🛠️dev", file=(path:string)=>pathToFileURL(resolve(root,path)).href;

async function handshake(variant:string){
 const base=resolve(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});
 const directory=mkdtempSync(join(base,"sa-")),live=join(directory,"l"),scratch=join(directory,"s"),argv=["dev","playground",variant,"react","prototype","--source-cut"];let phase:any;
 mock.module(file(repo+"/⚡️caching/📦️artifacts/💾️storage/🟦️.ts"),()=>({withArtifactScratchV1:async(_o:any,body:any)=>{mkdirSync(scratch,{recursive:true});try{return await body({});}finally{rmSync(scratch,{recursive:true,force:true});}},withArtifactDestinationTaskV1:async(_t:any,_i:any,body:any)=>body({directory:scratch,control:phase})}));
 try{
  mkdirSync(join(live,"node_modules"),{recursive:true});writeFileSync(join(live,"package.json"),"{}");
  const caller=file(repo+"/🏗️build/📥️caller/🟦️.ts"),cutFile=file(dev+"/📸️cut/🟦️.ts"),entry=file(dev+"/📸️cut/🚪️entry/🟦️.ts"),birth=file(dev+"/🌱️birth/📨️playground-request/🟦️.ts"),routing=import.meta.resolve("@semio-tech/process/routing");
  writeFileSync(join(live,"📜️script.ts"),`import {receiveScriptProcessInvocation} from ${JSON.stringify(routing)};import {withRootReceivedPlaygroundV1,rootReceivedPlaygroundV1} from ${JSON.stringify(entry)};import {requireReceivedPlaygroundCutV1} from ${JSON.stringify(cutFile)};import {readOwnedBuildInvocationV1} from ${JSON.stringify(caller)};import {rootDevPlaygroundRequestV1} from ${JSON.stringify(birth)};await receiveScriptProcessInvocation(process.env,async invocation=>{const argv=process.argv.slice(2);let held;await withRootReceivedPlaygroundV1(process.cwd(),argv,invocation,async()=>{held=rootReceivedPlaygroundV1(invocation);const original=readOwnedBuildInvocationV1(held.workspace,invocation,argv);requireReceivedPlaygroundCutV1(invocation,held.cut);let forged=false;try{requireReceivedPlaygroundCutV1({...invocation},held.cut);forged=true}catch{}process.stdout.write(JSON.stringify({args:original.arguments,argv,request:rootDevPlaygroundRequestV1(argv),workspace:held.workspace,root:held.root,forged})+'\\n');});if(rootReceivedPlaygroundV1(invocation)!==undefined)throw Error('expired authority');});`);
  const {createNativeBuildCallerCapabilitiesV1}=await import(caller),{withOwnedPlaygroundSourceCutV1,withOwnedPlaygroundSourceOverlayV1,withOwnedPlaygroundOverlayChildV1}=await import(cutFile),capabilities=createNativeBuildCallerCapabilitiesV1(live,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:sourcing-authority",maximumElapsedMilliseconds:10000},capabilities,Date.now()),async original=>withOwnedPlaygroundSourceCutV1(live,original,argv,async(cut:any,control:any)=>{phase=control;await withOwnedPlaygroundSourceOverlayV1(original,cut,control,async(overlay:any)=>{const run=await withOwnedPlaygroundOverlayChildV1(original,cut,overlay,control,{body:async(channel:any)=>JSON.parse((await readOwnedCommandChannelLineV1(channel))!)});expect(run.capture.status).toBe(0);expect(run.value).toEqual({args:["repo",...argv],argv,request:{variant,renderer:"react",profile:"prototype",sourceCut:true},workspace:live,root:overlay.root,forged:false});});}));
 }finally{mock.restore();rmSync(directory,{recursive:true,force:true});}
}

if(process.env.SEMIO_SOURCING_HANDSHAKE_CHILD==="1"){
 test("issued Space overlay child receives exact Original and live authority",()=>handshake("s"));
 test("issued Sourcing overlay child receives exact Original and live authority",()=>handshake("sourcing"));
}else{
 test("Space and Sourcing overlay handshakes run with isolated storage",()=>{
  const result=Bun.spawnSync([process.execPath,"test",import.meta.path],{cwd:root,env:{...process.env,SEMIO_SOURCING_HANDSHAKE_CHILD:"1"},stdout:"pipe",stderr:"pipe"});
  expect(result.exitCode,new TextDecoder().decode(result.stderr)).toBe(0);
 });
}

