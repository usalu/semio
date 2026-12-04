import {test,expect,mock} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "@semio-tech/process/routing";
import {readOwnedCommandChannelLineV1} from "@semio-tech/process/execution";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../🏗️build/📥️caller/🟦️.ts";
import {withOwnedPlaygroundSourceCutV1,withOwnedPlaygroundSourceOverlayV1,withOwnedPlaygroundOverlayChildV1} from "../../🟦️.ts";
import {Database} from "bun:sqlite";
import fixture from "./entry-child.json" with {type:"json"};

test("root received authority belongs to the exact live issued child",async()=>{
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated");
 const directory=mkdtempSync(join(base,"cut-entry-")),live=join(directory,"live"),scratch=join(directory,"scratch"),argv=["dev","playground","s","react","prototype"];
 const storageUrl=new URL("../../../../../⚡️caching/📦️artifacts/💾️storage/🟦️.ts",import.meta.url).href;let phase:any;
 mock.module(storageUrl,()=>({withArtifactScratchV1:async(_options:any,body:any)=>{mkdirSync(scratch,{recursive:true});try{return await body({});}finally{rmSync(scratch,{recursive:true,force:true});}},withArtifactDestinationTaskV1:async(_token:any,_invocation:any,body:any)=>body({directory:scratch,control:phase})}));
 try{
  mkdirSync(join(live,"node_modules"),{recursive:true});writeFileSync(join(live,"package.json"),"{}");
  const entry=new URL("../../🚪️entry/🟦️.ts",import.meta.url).href,routing=import.meta.resolve("@semio-tech/process/routing");
  writeFileSync(join(live,"📜️script.ts"),`import {receiveScriptProcessInvocation} from ${JSON.stringify(routing)};import {withRootReceivedPlaygroundV1,rootReceivedPlaygroundV1,admitRootReceivedPlaygroundDependenciesV1} from ${JSON.stringify(entry)};await receiveScriptProcessInvocation(process.env,async original=>{let held;await withRootReceivedPlaygroundV1(process.cwd(),process.argv.slice(2),original,async()=>{held=rootReceivedPlaygroundV1(original);let forged=false;try{forged=admitRootReceivedPlaygroundDependenciesV1({...original})}catch{}process.stdout.write(JSON.stringify({root:held.root,workspace:held.workspace,admitted:admitRootReceivedPlaygroundDependenciesV1(original),forged})+'\\n');});if(rootReceivedPlaygroundV1(original)!==undefined||admitRootReceivedPlaygroundDependenciesV1(original))throw Error('expired authority');});`);
  const capabilities=createNativeBuildCallerCapabilitiesV1(live,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});
  const db=new Database(":memory:");try{const oracle=db.query("select json_extract(?1,'$.issued') issued,json_extract(?1,'$.copied') copied,json_extract(?1,'$.expired') expired").get(JSON.stringify(fixture)) as {issued:number;copied:number;expired:number};expect(oracle).toEqual({issued:1,copied:0,expired:0});
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:entry-child",maximumElapsedMilliseconds:10000},capabilities,Date.now()),async original=>withOwnedPlaygroundSourceCutV1(live,original,argv,async(cut,control)=>{phase=control;await withOwnedPlaygroundSourceOverlayV1(original,cut,{} as never,control,control,async overlay=>{const run=await withOwnedPlaygroundOverlayChildV1(original,cut,overlay,control,async channel=>JSON.parse((await readOwnedCommandChannelLineV1(channel))!));expect(run.capture.status).toBe(0);expect(run.value).toEqual({root:overlay.root,workspace:live,admitted:Boolean(oracle.issued),forged:Boolean(oracle.copied)});});}));}finally{db.close();}
 }finally{mock.restore();rmSync(directory,{recursive:true,force:true});}
});
