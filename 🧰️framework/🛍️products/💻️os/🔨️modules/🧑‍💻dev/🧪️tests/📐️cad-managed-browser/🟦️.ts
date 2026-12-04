import {readFile} from "node:fs/promises";
import {cadSceneRowsV1,cadHistoryArchiveAcceptedV1} from "./📜️history-archive.ts";
import {cadBrowserPhasesV1} from "./📜️phases.ts";
import {randomBytes} from "node:crypto";
import {readOwnedCadServeReceiptV1} from "../../🔌️vite-plugins/🧾️serve-receipt/🟦️.ts";
import {completeManagedCadPublicationV1,readManagedCadReferenceV1,verifyManagedCadPublicationV1} from "./📜️publication.ts";
import {expect,test} from "bun:test";
import {createServer} from "node:net";
import {join} from "node:path";
import {receiveScriptProcessInvocation,withScriptInvocationSignalV1} from "@semio-tech/process/routing";
import {devServeCommandV1,ensureDevServe} from "../../🚀️local-hub/🏃️execution/🟦️.ts";
import {awaitBeacon,dismissIntroduction} from "../🧮️program-matrix/🟦️.ts";
import {prepareRepositoryBrowserV1} from "../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";
import {browserLaunchOptionsV1,launchBrowserV1} from "../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

/** 🌐️ Selects an unused loopback port without inheriting another serve. */
async function freePortV1():Promise<number>{
 const server=createServer();
 await new Promise<void>((done,fail)=>{server.once("error",fail);server.listen(0,"127.0.0.1",done);});
 const address=server.address();if(address===null||typeof address==="string")throw Error("Loopback port required");
 await new Promise<void>((done,fail)=>server.close(error=>error?fail(error):done()));return address.port;
}

/** 📐️ A managed CAD serve must preserve edited History and a public archive in each supported language. */
test("managed CAD preserves edited History and archive in English and German",async()=>{
 await receiveScriptProcessInvocation(process.env,async original=>{
  const root=process.cwd(),phases=cadBrowserPhasesV1(original.control.signal,fixture.preparationMs,fixture.executionMs),artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;let signal=phases.preparation;
  try{
  if(!artifacts)throw Error("Original browser test artifact directory required");
  await withScriptInvocationSignalV1(original,signal,invocation=>prepareRepositoryBrowserV1(root,invocation));signal.throwIfAborted();
  const nonce=randomBytes(16).toString("hex"),port=await freePortV1();expect(devServeCommandV1({port,variant:"cad",renderer:"react",profile:"prototype",hubUrl:null,logPath:""}).args).toEqual(["run",fixture.target]);
  const serveLog=join(artifacts,"cad-managed-serve.log");
  const serve=await ensureDevServe({repoRoot:root,port,variant:"cad",renderer:"react",profile:"prototype",signal,bootBoundMs:fixture.preparationMs,cadReceiptNonce:nonce,logPath:serveLog,onProgress:(_status,line)=>process.stderr.write(line+"\n")}).catch(async error=>{
   const log=Bun.file(serveLog);
   if(await log.exists()){
    const tail=await log.slice(Math.max(0,log.size-4096)).text().catch(()=>undefined);
    if(tail)process.stderr.write("Managed CAD serve log tail:\n"+tail+"\n");
   }
   throw error;
  });
  if(serve.reused)throw Error("A fresh owned CAD serve is required");
  let browser:Awaited<ReturnType<typeof launchBrowserV1>>|undefined;
  const cancel=()=>{void browser?.close().catch(()=>undefined);};original.control.signal.addEventListener("abort",cancel,{once:true});
  try{
   const holder=await readOwnedCadServeReceiptV1(serve.url,nonce),reference=await readManagedCadReferenceV1(root,signal);await verifyManagedCadPublicationV1(serve.url,reference,signal);process.stderr.write("Owned CAD activation source: "+holder.sourceContentSha256+"; published component: "+reference.rawComponentSha256+"\n");
   signal=phases.beginExecution();signal.addEventListener("abort",cancel,{once:true});
   browser=await launchBrowserV1(browserLaunchOptionsV1());signal.throwIfAborted();
   for(const row of fixture.languages){
    signal.throwIfAborted();const context=await browser.newContext({locale:row.locale,viewport:{width:1800,height:1100}}),page=await context.newPage(),faults:string[]=[];
    try{
     page.on("pageerror",error=>faults.push(error.message));
     page.on("response",response=>{if(response.status()>=400)faults.push("HTTP "+response.status());});
     await page.goto(serve.url,{waitUntil:"domcontentloaded",timeout:60000});
     expect(await awaitBeacon(page,Date.now()+300000)).toMatch(/^ready/u);await dismissIntroduction(page);expect(await page.evaluate(()=>document.documentElement.lang)).toBe(row.language);
     await page.getByRole("tabpanel",{name:row.window,exact:true}).waitFor({state:"visible",timeout:120000});
     const panel=page.getByRole("button",{name:row.panel,exact:true}).or(page.getByRole("tab",{name:row.panel,exact:true})).first();
     if(await panel.getAttribute("aria-pressed")!=="true"&&await panel.getAttribute("aria-selected")!=="true")await panel.click({timeout:60000});
     const count=()=>page.evaluate(()=>[...document.querySelectorAll("[role=treeitem]")].filter(item=>item.getAttribute("aria-posinset")==="1"&&item.getAttribute("aria-level")==="1").reduce((sum,item)=>sum+Number(item.getAttribute("aria-setsize")??0),0));
     await page.waitForFunction(()=>[...document.querySelectorAll("[role=treeitem]")].some(item=>item.getAttribute("aria-posinset")==="1"&&Number(item.getAttribute("aria-setsize"))>0),undefined,{timeout:240000});
     let before=await count(),stable=Date.now();const deadline=Date.now()+120000;
     while(Date.now()-stable<6000){signal.throwIfAborted();if(Date.now()>deadline)throw Error("CAD tree did not settle");await page.waitForTimeout(500);const value=await count();if(value!==before){before=value;stable=Date.now();}}
     const scene=async()=>{const panes=await Promise.all(row.windows.map(async(name,index)=>{const pane=page.getByRole("tabpanel",{name,exact:true}),text=await pane.locator("[data-instances-json]").first().getAttribute("data-instances-json");if(text===null)throw Error("CAD pane has no scene witness");return cadSceneRowsV1(index,JSON.parse(text));}));return panes.flat().sort();};
     const waitScene=async(check:(current:string[])=>boolean)=>{const until=Date.now()+120000;while(Date.now()<until){signal.throwIfAborted();try{const current=await scene();if(check(current))return current;}catch{}await page.waitForTimeout(500);}throw Error("CAD scene did not reach the required state");};
     const palette=async(action:string,commandId?:string)=>{
      await page.keyboard.press("Escape");await page.evaluate(()=>{if(document.activeElement instanceof HTMLElement)document.activeElement.blur();document.body.focus();});
      await page.keyboard.press(process.platform==="darwin"?"Meta+p":"Control+p");
      const input=page.locator("[role=dialog] [data-slot=command-input]").first();await input.waitFor({state:"visible",timeout:15000});await input.fill(action);
      const matches=(text:string)=>{const value=text.trimStart();return value.startsWith(action)&&!/[a-z]/iu.test(value.charAt(action.length));};
      const option=commandId?page.locator(`[data-command-item-id$="${commandId}"]`).first():page.getByRole("option").filter({hasText:action}).first();await option.waitFor({state:"visible",timeout:10000});
      let selected=false;for(let step=0;step<12;step++){const active=page.locator("[role=option][aria-selected=true]").first(),text=await active.innerText().catch(()=>""),id=await active.getAttribute("data-command-item-id").catch(()=>null);if(commandId?id?.endsWith(commandId):matches(text)){selected=true;break;}await page.keyboard.press("ArrowDown");}
      if(!selected)throw Error("Exact CAD action was not selected");await page.keyboard.press("Enter");
     };
     const initial=await waitScene(current=>current.length>0);await palette(row.action);
     await page.waitForFunction(expected=>[...document.querySelectorAll("[role=treeitem]")].filter(item=>item.getAttribute("aria-posinset")==="1"&&item.getAttribute("aria-level")==="1").reduce((sum,item)=>sum+Number(item.getAttribute("aria-setsize")??0),0)===expected,before+1,{timeout:60000});
     const edited=await waitScene(current=>cadHistoryArchiveAcceptedV1(initial,current,current,"edited"));
     await palette(row.undo);await waitScene(current=>cadHistoryArchiveAcceptedV1(initial,edited,current,"undo"));
     await palette(row.redo);await waitScene(current=>cadHistoryArchiveAcceptedV1(initial,edited,current,"redo"));
     const download=page.waitForEvent("download",{timeout:30000});void download.catch(()=>{});await palette(row.exportDocument,"editor.exportArtifactDocument");const file=await download;expect(file.suggestedFilename().endsWith(".semio-archive")).toBe(true);const archive=await readFile(await file.path());expect(archive.length).toBeGreaterThan(0);
     await page.reload({waitUntil:"domcontentloaded",timeout:60000});expect(await awaitBeacon(page,Date.now()+300000)).toMatch(/^ready/u);await dismissIntroduction(page);
     const filename=`cad-managed-${row.language}-${nonce}.semio-archive`,opened=page.getByText(row.opened.replace("{file}",filename),{exact:true}).waitFor({state:"visible",timeout:240000});void opened.catch(()=>{});
     const chooser=page.waitForEvent("filechooser",{timeout:20000});void chooser.catch(()=>{});await palette(row.importDocument,"editor.importArtifactDocument");await (await chooser).setFiles({name:filename,mimeType:"application/octet-stream",buffer:archive});await opened;
     await waitScene(current=>cadHistoryArchiveAcceptedV1(initial,edited,current,"restored"));expect(faults).toEqual([]);
    }finally{await context.close();}
   }
   await completeManagedCadPublicationV1(serve.url,nonce,holder,reference,signal);
  }finally{original.control.signal.removeEventListener("abort",cancel);signal.removeEventListener("abort",cancel);await browser?.close().catch(()=>undefined);await serve.stop();}
  }finally{phases.dispose();}
 });
},fixture.preparationMs+fixture.executionMs);
