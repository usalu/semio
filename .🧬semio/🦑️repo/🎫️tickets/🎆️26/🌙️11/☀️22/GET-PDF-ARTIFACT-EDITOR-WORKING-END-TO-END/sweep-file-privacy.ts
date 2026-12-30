import type { Browser } from "playwright";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import { realpath } from "node:fs/promises";
import { python } from "./command-python.ts";
import { awaitBeacon, dismissIntroduction, out, pdfPaneControls, runSteps, verdicts } from "./journey-kit.ts";
import { observePrivacy } from "./privacy-network-observer.ts";

const site=process.env.PDF_PANE_URL;
if (!site || !process.env.PDF_JOURNEY_OUT) throw Error("Set a loopback PDF_PANE_URL and separate PDF_JOURNEY_OUT");
const allowed=new Set(["PDF_PANE_URL","PDF_JOURNEY_OUT","PDF_ACCEPTANCE_PYTHON"]);
for(const key of Object.keys(process.env)) if(key.startsWith("PDF_")&&!allowed.has(key)) throw Error("Unsupported PDF override");
const outputRelative=relative(await realpath(resolve(import.meta.dir,"🗑️generated")),await realpath(out));
if (!outputRelative || isAbsolute(outputRelative) || outputRelative===".." || outputRelative.startsWith(`..${sep}`)) throw Error("Privacy evidence must stay in the ticket generated directory");
const url=new URL(site);
if (url.protocol!=="http:" || url.hostname!=="127.0.0.1" || !url.port || url.pathname!=="/" || url.search || url.hash || url.username || url.password) throw Error("Expected exact loopback HTTP origin");
const command=(mode:string,path:string)=>{
  const result=Bun.spawnSync([...python,join(import.meta.dir,"privacy-pdf-fixture.py"),mode,path],{stdout:"ignore",stderr:"ignore",timeout:120000});
  return result.exitCode===0;
};

async function privacy(browser:Browser) {
  let phase="fixture", ok=false, closeFailed=false;
  const evidence:Record<string,unknown>={coverage:"page and page-attached dedicated worker CDP request events only"};
  const source=join(out,"privacy-source.pdf"), saved=join(out,"privacy-saved.pdf");
  let context:Awaited<ReturnType<Browser["newContext"]>>|undefined;
  let finish:(()=>Promise<{counts:Record<string,number>;total:number;dropped:number;workers:number;malformed:number;observationErrors:number;disallowed:number}>)|undefined;
  try {
    if(!command("make",source)) throw Error("fixture");
    context=await browser.newContext({locale:"en-US",acceptDownloads:true});
    const page=await context.newPage();
    phase="observe";
    finish=await observePrivacy(context,page,url.href);
    await page.addInitScript(()=>{
      Object.defineProperty(window,"__privacyOpened",{value:{done:false}});
      const state=(window as unknown as {__privacyOpened:{done:boolean}}).__privacyOpened;
      new MutationObserver(()=>{
        if(document.querySelector('[data-semio-transient-notice][data-notice-code="shell.documentTransfer.file-opened"]')) state.done=true;
      }).observe(document,{subtree:true,childList:true,attributes:true});
    });
    phase="boot";
    await page.goto(url.href,{waitUntil:"domcontentloaded"});
    const ready=await awaitBeacon(page,Date.now()+240000);
    if (!ready?.startsWith("ready")) throw Error("not ready");
    await dismissIntroduction(page);
    const controls=pdfPaneControls(page);
    phase="open";
    const [chooser]=await Promise.all([page.waitForEvent("filechooser",{timeout:30000}),controls.press("openArtifactFile")]);
    await chooser.setFiles(source);
    await page.waitForFunction(()=> (window as unknown as {__privacyOpened?:{done:boolean}}).__privacyOpened?.done===true,undefined,{timeout:120000});
    phase="edit";
    await controls.press("insert-text");
    if (await page.locator(await controls.fieldSelector("insert-text","page")).count()===0) await controls.press("insert-text");
    for(const [key,value] of Object.entries({page:"1",x:"72",y:"700",text:"Privacy edit",height:"14"})) await (await controls.field("insert-text",key)).fill(value);
    await controls.submit("insert-text");
    await page.waitForTimeout(3000);
    phase="save";
    const [download]=await Promise.all([page.waitForEvent("download",{timeout:120000}),controls.press("saveArtifactFile")]);
    await download.saveAs(saved);
    phase="readers";
    if(!command("check",saved)) throw Error("readers");
    evidence.readers="pypdf and PyMuPDF";
    await page.waitForTimeout(1500);
    ok=true;
  } catch {
    evidence.failedPhase=phase;
  } finally {
    if(finish) {
      try {
        const observed=await finish();
        evidence.network=observed;
        if(!observed.total || !observed.workers || observed.disallowed || observed.dropped || observed.malformed || observed.observationErrors) ok=false;
      } catch { evidence.observerFailed=true; ok=false; }
    } else ok=false;
    try { await context?.close(); } catch { closeFailed=true;ok=false; }
    evidence.contextCloseFailed=closeFailed;
    verdicts.push({step:"neutral PDF open edit save has no observed nonlocal or unsafe requests",pass:ok,evidence});
  }
}
await runSteps(["privacy"],{privacy});
