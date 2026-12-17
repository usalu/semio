import assert from "node:assert/strict";
import {mkdir} from "node:fs/promises";
import {join,resolve} from "node:path";
import {chromium,type Browser} from "playwright";
import {BundleScript,ScriptRouter,receiveScriptProcessInvocation,runScriptMain,requireIssuedResourceControlInvocationV1} from "@semio-tech/process/routing";
import {scriptCompilerAdmissionControlV1,type CompilerAdmissionControl} from "@semio-tech/process/compiler-capacity";
import type {ScriptInvocation} from "@semio-tech/process/routing";
import {withRasterCollabHost} from "./raster-collab-owned-host.ts";
import {rasterPageSession,trackRasterDocumentSocket} from "./raster-collab-pages.ts";
import {executeRasterScenario} from "./raster-two-client-plan.ts";
import {collabOutDir,collabActivateShellRuntime,collabStartUserDevServer,finishCollabDevServerV1,type CollabDevServerV1} from "../../../../../../../🌎️hub/🧪️tests/🤝️dev-collaboration/🧭️scope-and-dev-servers/🟦️.ts";
import {collabScanPort,collabStartHub,collabProvisionCredentials,collabSignIn,type CollabHubHandle} from "../../../../../../../🌎️hub/🧪️tests/🤝️dev-collaboration/🏠️hub-start-and-credentials/🟦️.ts";
import {collabStartLinkRelay,COLLAB_E2E_LOCALES,COLLAB_E2E_USER1_EMAIL,COLLAB_E2E_USER1_PASSWORD,COLLAB_E2E_USER2_EMAIL,COLLAB_E2E_USER2_PASSWORD,type CollabLinkRelay} from "../../../../../../../🌎️hub/🧪️tests/🤝️dev-collaboration/⚙️constants-relay-and-recorder/🟦️.ts";
import {collabClickToolbarButton,collabWaitForDialog,collabSelectOption,collabSubmitDialog,collabWaitForNamedRow,collabWaitForRow,collabOpenSpace,collabRowAction,collabCreateArtifact,collabWaitForApp} from "../../../../../../../🌎️hub/🧪️tests/🤝️dev-collaboration/🖱️ui-driving-and-row-waits/🟦️.ts";

export async function runRasterCollaboration(invocation:ScriptInvocation,control:CompilerAdmissionControl,capturePath:string):Promise<void>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 await withRasterCollabHost(invocation,control,resolve(capturePath),async scope=>{
  const taken=new Set<number>(),hubPort=collabScanPort("S_COLLAB_HUB_PORT",taken),firstPort=collabScanPort("S_COLLAB_USER1_PORT",taken),secondPort=collabScanPort("S_COLLAB_USER2_PORT",taken);
  const output=collabOutDir();await mkdir(join(output,"user1"),{recursive:true});await mkdir(join(output,"user2"),{recursive:true});
  let hub:CollabHubHandle|undefined,browser:Browser|undefined;const servers:CollabDevServerV1[]=[],relays:CollabLinkRelay[]=[];
  let failure:unknown;
  try{
   await collabProvisionCredentials();hub=await collabStartHub(scope.host,hubPort,"boot");
   if(process.env.S_COLLAB_SKIP_ACTIVATE!=="1")collabActivateShellRuntime();
   const base=`http://127.0.0.1:${hubPort}`;
   relays.push(await collabStartLinkRelay(base),await collabStartLinkRelay(base));
   servers.push(await collabStartUserDevServer({port:firstPort,hubUrl:relays[0]!.url,user:COLLAB_E2E_USER1_EMAIL}));
   servers.push(await collabStartUserDevServer({port:secondPort,hubUrl:relays[1]!.url,user:COLLAB_E2E_USER2_EMAIL}));
   browser=await chromium.launch({headless:false,args:["--enable-unsafe-webgpu","--ignore-gpu-blocklist"]});
   const first=await (await browser.newContext({viewport:{width:1440,height:900},locale:"en",acceptDownloads:true})).newPage();
   const second=await (await browser.newContext({viewport:{width:1440,height:900},locale:"en",acceptDownloads:true})).newPage();
   const trackers=[trackRasterDocumentSocket(first),trackRasterDocumentSocket(second)] as const;
   await first.goto(`http://127.0.0.1:${firstPort}/`,{waitUntil:"domcontentloaded",timeout:120_000});
   await second.goto(`http://127.0.0.1:${secondPort}/`,{waitUntil:"domcontentloaded",timeout:120_000});
   await collabWaitForApp(first,"s-home-create-space",120_000);await collabWaitForApp(second,"s-home-create-space",120_000);
   await collabSignIn(first,COLLAB_E2E_USER1_EMAIL,COLLAB_E2E_USER1_PASSWORD);
   await collabSignIn(second,COLLAB_E2E_USER2_EMAIL,COLLAB_E2E_USER2_PASSWORD);
   const name=`Raster collaboration ${Date.now()}`;
   await collabClickToolbarButton(first,"s-home-create-space");await collabWaitForDialog(first);
   await first.locator("#name").fill(name);await collabSelectOption(first,"kind",COLLAB_E2E_LOCALES.en.studio);
   await collabSelectOption(first,"visibility",COLLAB_E2E_LOCALES.en.public);await collabSubmitDialog(first);
   const spaceId=await collabWaitForNamedRow(first,"space",name,30_000);
   await collabRowAction(first,"space",spaceId,"share");await collabWaitForDialog(first);
   await first.locator("#email").fill(COLLAB_E2E_USER2_EMAIL);await collabSelectOption(first,"role",COLLAB_E2E_LOCALES.en.author);await collabSubmitDialog(first);
   await collabWaitForRow(second,"space",spaceId,120_000);await collabOpenSpace(first,spaceId);await collabOpenSpace(second,spaceId);
   const documentId=await collabCreateArtifact(first,"Raster collaboration","2d.raster");
   trackers[0].bind(spaceId,documentId);trackers[1].bind(spaceId,documentId);
   await collabWaitForRow(second,"artifact",documentId,120_000);await collabRowAction(second,"artifact",documentId,"open");
   await Promise.all([first,second].map(page=>page.locator('[data-surface-id$=":raster-composite"] canvas').first().waitFor({state:"visible",timeout:240_000})));
   const session=rasterPageSession([first,second],[relays[0]!,relays[1]!],spaceId,documentId,[trackers[0],trackers[1]]);
   await Promise.all([session.waitConnected(1),session.waitConnected(2)]);await executeRasterScenario(session);
  }catch(error){failure=error;}finally{
   const errors:unknown[]=[];if(failure)errors.push(failure);
   try{await browser?.close();}catch(error){errors.push(error);}
   for(const relay of relays)try{await relay.close();}catch(error){errors.push(error);}
   for(const server of servers)try{await finishCollabDevServerV1(server);}catch(error){errors.push(error);}
   try{await hub?.kill();}catch(error){errors.push(error);}
   if(errors.length===1)throw errors[0];if(errors.length)throw new AggregateError(errors,"Raster collaboration and cleanup failed");
  }
 });
}
export class RasterCollaborationScript extends BundleScript{
 async run(segments:string[]):Promise<void>{
  const index=segments.indexOf("--candidate-capture");
  assert(index>=0&&segments[index+1],"Pass --candidate-capture with a verified release Cargo capture");
  const control=scriptCompilerAdmissionControlV1(this.invocation,"raster-collaboration",0);
  await runRasterCollaboration(this.invocation,control,segments[index+1]!);
 }
}
const router=new ScriptRouter(import.meta.dir).registerLazy("run",async()=>RasterCollaborationScript);
if(import.meta.main)await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(router,{invocation,defaultCommand:"run"}));
