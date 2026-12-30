/** 💾️ Receipt-bound offline persistence diagnostic; no promotion proof is written.
 * `repo tools exec --light bun -- <ticket>/offline-persistence-diagnostic.ts <candidate> [chrome-channel]` */
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,readFile,realpath,rename,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import type {Page} from "playwright";
import {Flow,texts,watchPageErrors,watchSiteRequests} from "./flow-acceptance";
import {flowBrowserContextOptions} from "./site/browser-context";
import {serveFlowSiteV1} from "./site/serve";
import {offlineNavigationFailureV1,offlinePersistenceVerdictV1,runOfflinePersistenceCaseV1} from "./site/offline-persistence-verdict";
import {admitCandidateComponents} from "./candidate-components";
import {matchesEvaluatedScalarV1} from "./runnable-proof";
import fixture from "../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🌊️flow/🔣️.json" with {type:"json"};
import newDocument from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🆕️new-document/🧫️fixtures/🔣️.json" with {type:"json"};
import {BROWSER_LAST_DOCUMENT_KEY_V1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧭️session/🟦️.ts";
import {BROWSER_STORE_POLICY_V1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import {SITE_MANIFEST,readSitePromotionCandidateV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";

const folder=process.argv[2];if(!folder)throw Error("Give the published candidate folder");
const repository=resolve(import.meta.dir,"../../../../../../..");process.env.PLAYWRIGHT_BROWSERS_PATH??=join(repository,".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const {chromium}=await import(join(repository,"node_modules/playwright/index.mjs"));
const {expect:baseExpect}=await import(join(repository,"node_modules/@playwright/test/index.mjs"));
const expect=baseExpect.configure({timeout:30_000}),candidate=await realpath(folder),manifest=join(candidate,SITE_MANIFEST);
const receiptHash=async()=>createHash("sha256").update(await readFile(manifest)).digest("hex"),receiptSha256=await receiptHash(),checked=await readSitePromotionCandidateV1(candidate,receiptSha256);
const files=new Map(checked.files.map(({path,sha256})=>[path,sha256])),output=join(import.meta.dir,"🗑️generated","acceptance");await mkdir(output,{recursive:true});
const reportRoot=await mkdtemp(join(output,`offline-${checked.release}-`)),server=await serveFlowSiteV1(candidate,0,files),cases:Record<string,unknown>[]=[];
let browser:Awaited<ReturnType<typeof chromium.launch>>|undefined;
try{
 const descriptors=await admitCandidateComponents(server.origin,checked.release,files);
 browser=await chromium.launch({headless:true,args:["--enable-unsafe-webgpu","--enable-gpu",...(process.platform==="darwin"?["--use-angle=metal"]:[])],...(process.argv[3]?{channel:process.argv[3]}:{})});
 for(const language of ["en","de"] as const){
  const context=await browser.newContext(flowBrowserContextOptions(language)),evidence:Record<string,unknown>={};
  let original:{document:string|null;actor:string|null}|undefined,node:string|undefined,editor:Page|undefined;
  const identity=async(page:Page)=>page.evaluate(([documentKey,actorKey])=>({document:localStorage.getItem(documentKey),actor:localStorage.getItem(actorKey)}),[BROWSER_LAST_DOCUMENT_KEY_V1,`${BROWSER_STORE_POLICY_V1.name}:actor`]);
  const observe=(page:Page)=>({errors:watchPageErrors(page),requests:watchSiteRequests(page,server.origin,checked.release)});
  const {operator,input,output:channel,value}=fixture.firstVisit,offlineValue=37;
  const evaluated=async(flow:Flow,expected:number)=>expect.poll(async()=>matchesEvaluatedScalarV1(await flow.node(node!).textContent()??"",flow.text.ui("result"),flow.text.channel(operator,channel),expected),{message:"the exact node has the expected evaluated output",timeout:60_000}).toBe(true);
  const saved=async(page:Page)=>{const state=page.locator('[data-semio-save-state="saved"]');await expect(state).toBeVisible({timeout:60_000});await page.waitForTimeout(2_000);await expect(state).toBeVisible();};
  try{
   const outcome=await runOfflinePersistenceCaseV1(language,{
    offlineEdit:async()=>{
     editor=await context.newPage();const observed=observe(editor),flow=new Flow(editor,texts(language));
     await flow.open(server.origin,false);await flow.command(newDocument.label[language],newDocument.commandId);
     await expect.poll(async()=>(await flow.snapshot()).widgets.length).toBe(0);
     node=await flow.insert(operator);await flow.set(node,flow.text.channel(operator,input),value);await evaluated(flow,value);await saved(editor);
     original=await identity(editor);if(!original.document||!original.actor)throw Error("Saved document or actor identity unavailable");
     if(observed.errors.length||observed.requests.length)throw Error(`Online setup reported ${observed.errors.length} page and ${observed.requests.length} request failures`);
     await context.setOffline(true);await expect.poll(()=>editor!.evaluate(()=>navigator.onLine)).toBe(false);
     const before=observed.requests.length;await flow.set(node,flow.text.channel(operator,input),offlineValue);await evaluated(flow,offlineValue);await saved(editor);
     evidence.offlineRequests=observed.requests.slice(before);evidence.offlinePageErrors=observed.errors;
     if(observed.errors.length)throw Error("The offline edit reported page errors");
     evidence.document=original.document;evidence.node=node;evidence.offlineValue=offlineValue;evidence.navigatorOffline=true;
     await editor.close();editor=undefined;
    },
    coldOffline:async()=>{
     const page=await context.newPage(),observed=observe(page);
     try{
      let response;
      try{response=await page.goto(server.origin.href,{waitUntil:"domcontentloaded",timeout:30_000});}
      catch(error){const message=String(error instanceof Error?error.message:error);evidence.coldNavigationError=message.slice(0,2000);evidence.coldRequests=observed.requests;if(offlineNavigationFailureV1(message)==="unavailable"&&observed.errors.length===0)return "unavailable";throw error;}
      if(!response||!response.ok())throw Error(`Cold offline document navigation returned ${response?.status()??"no response"}`);
      await expect.poll(()=>page.evaluate(()=>navigator.onLine)).toBe(false);
      const flow=new Flow(page,texts(language));await expect(flow.graph).toBeVisible({timeout:60_000});
      expect(await identity(page)).toEqual(original);expect((await flow.snapshot()).widgets.some(widget=>widget.id===node)).toBe(true);await evaluated(flow,offlineValue);
      evidence.coldRequests=observed.requests;evidence.coldPageErrors=observed.errors;
      if(observed.errors.length||observed.requests.length)throw Error("Cold offline page reported a page or site request failure");
      return "passed";
     }finally{await page.close().catch(()=>{});}
    },
    onlineReload:async()=>{
     await context.setOffline(false);const page=await context.newPage(),observed=observe(page);
     try{
      const flow=new Flow(page,texts(language));await flow.open(server.origin,false);await expect.poll(()=>page.evaluate(()=>navigator.onLine)).toBe(true);
      expect(await identity(page)).toEqual(original);expect((await flow.snapshot()).widgets.some(widget=>widget.id===node)).toBe(true);await evaluated(flow,offlineValue);
      evidence.onlineRequests=observed.requests;evidence.onlinePageErrors=observed.errors;
      if(observed.errors.length||observed.requests.length)throw Error("Reconnected page reported a page or site request failure");
     }finally{await page.close().catch(()=>{});}
    },
   });
   cases.push({...outcome,evidence});
  }finally{await context.setOffline(false).catch(()=>{});await editor?.close().catch(()=>{});await context.close();}
 }
 const receiptUnchanged=await receiptHash().then(hash=>hash===receiptSha256,()=>false),verdict=offlinePersistenceVerdictV1(cases as never,receiptUnchanged),report={kind:"offline-persistence-diagnostic",candidate,release:checked.release,receiptSha256,receiptUnchanged,descriptors,browserChannel:process.argv[3]??"bundled-chromium",origin:server.origin.href,cases,verdict,limitation:"Same-context new pages, not a browser restart. An explicitly disconnected offline navigation is a partial observation, not proof of missing service-worker support. The reconnected reload verdict is separate; no promotion authority."};
 const path=join(reportRoot,"offline-persistence.json");await writeFile(path+".new",JSON.stringify(report,null,2)+"\n");await rename(path+".new",path);console.log(`Offline persistence ${verdict}: ${path}`);if(verdict!=="passed")process.exitCode=verdict==="partial"?2:1;
}finally{await browser?.close();await server.close();}
