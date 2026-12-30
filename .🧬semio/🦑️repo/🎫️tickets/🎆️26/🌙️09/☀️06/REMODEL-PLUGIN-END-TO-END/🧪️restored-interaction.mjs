import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { mkdirSync, readdirSync, writeFileSync } from "node:fs";
const ticket=dirname(fileURLToPath(import.meta.url)), repo=resolve(ticket,"../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(repo,".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium }=createRequire(join(repo,"package.json"))("@playwright/test");
const input=join(ticket,"🗑️generated/31-reconstructed-input/downloads");
const archive=join(input,readdirSync(input).find(f=>f.endsWith(".semio-archive")));
const out=join(ticket,"🗑️generated/restored-interaction");mkdirSync(out,{recursive:true});
const browser=await chromium.launch({headless:true,channel:"chromium",args:["--use-angle=swiftshader","--enable-unsafe-swiftshader"]});
const context=await browser.newContext({viewport:{width:1440,height:900},locale:"en-US"}), page=await context.newPage();
const began=Date.now(), events=[], log=(step,detail)=>{events.push({step,ms:Date.now()-began,...detail});console.log(JSON.stringify(events.at(-1)))};
const errors=[];page.on("pageerror",e=>errors.push(String(e)));page.on("console",m=>{if(m.type()==="error")errors.push(m.text().slice(0,400))});
const frames=page.locator('[id="framework.window.remodelingFrames"]'), gallery=frames.getByRole("region",{name:/All photos|Alle Fotos/}), shots=gallery.getByRole("list").getByRole("button");
const state=()=>page.evaluate(()=>({ transfer:!!document.querySelector('[data-semio-archive-import]'), saved:document.querySelector('[data-semio-browser-documents]')?.getAttribute("data-semio-browser-documents")??null, cover:!!document.querySelector('[data-semio-browser-document-opening]'), progress:[...document.querySelectorAll("progress")].map(e=>({label:e.getAttribute("aria-label"),value:e.getAttribute("value")})), alerts:[...document.querySelectorAll('[data-semio-transient-notice]')].map(e=>e.innerText.slice(0,160)), body:document.body.innerText.slice(0,500) }));
try{
 await page.goto("http://127.0.0.1:51818/",{timeout:120000});
 await page.locator('[id="ui.menuBar.file"]').waitFor({state:"visible",timeout:120000});
 await page.waitForTimeout(3000);
 await page.evaluate(()=>{window.__restoreSamples=[];const start=performance.now();window.__restoreTimer=setInterval(()=>{const a=document.querySelector('[data-semio-archive-import]'),b=document.querySelector('[data-semio-browser-documents]'),g=document.querySelector('[id="framework.window.remodelingFrames"] [role="region"]');let row={ms:Math.round(performance.now()-start),transfer:!!a,text:a?.innerText.slice(0,180)??"",saved:b?.getAttribute("data-semio-browser-documents")??null,gallery:!!g,buttons:g?.querySelectorAll('[role="list"] button').length??0};let all=window.__restoreSamples, prev=all.at(-1);if(!prev||JSON.stringify({...row,ms:0})!==JSON.stringify({...prev,ms:0}))all.push(row)},200)});
 const chooser=page.waitForEvent("filechooser",{timeout:30000});
 await page.locator('[id="ui.menuBar.file"]').first().click();
 await page.locator('[id="command.app.remodel.s.remodel.remodeling@1/*#editor.importArtifactDocument"]').first().click({timeout:15000});
 await (await chooser).setFiles(archive);log("selected",{});
 await gallery.waitFor({state:"visible",timeout:180000});
 await shots.nth(1).waitFor({state:"visible",timeout:30000});
 log("gallery-visible",{state:await state(),count:await shots.count(),name:await shots.nth(1).innerText()});
 if(process.argv.includes("--wait-ready")) {
   await page.locator('[data-semio-browser-documents="saved"]').waitFor({state:"visible",timeout:120000});
   await page.locator('progress[aria-label="Model view"]').waitFor({state:"hidden",timeout:120000});
   await page.waitForTimeout(2000);
   log("ready",{state:await state()});
 }
 await shots.nth(1).click({timeout:10000});
 await page.waitForTimeout(3000);
 log("first-click",{state:await state(),gallery:await gallery.isVisible().catch(()=>false),model:(await page.locator('[id="framework.window.remodelingMain"]').innerText({timeout:3000}).catch(()=>"missing")).slice(0,300)});
 const transfer=page.locator('[data-semio-archive-import]');
 await transfer.waitFor({state:"hidden",timeout:180000});
 log("transfer-hidden",{state:await state(),gallery:await gallery.isVisible().catch(()=>false)});
 await page.waitForTimeout(3000);
 if(!(await gallery.isVisible().catch(()=>false))) await frames.getByRole("button",{name:/All photos|Alle Fotos/}).click();
 await shots.nth(1).waitFor({state:"visible",timeout:30000});
 await shots.nth(1).click({timeout:10000});
 await page.waitForTimeout(3000);
 log("ready-click",{state:await state(),gallery:await gallery.isVisible().catch(()=>false),model:(await page.locator('[id="framework.window.remodelingMain"]').innerText()).slice(0,300)});
} catch(e){log("error",{error:String(e.stack??e)});process.exitCode=1}
finally {const samples=await page.evaluate(()=>{clearInterval(window.__restoreTimer);return window.__restoreSamples??[]}).catch(()=>[]);await page.screenshot({path:join(out,"last.png")}).catch(()=>{});writeFileSync(join(out,"report.json"),JSON.stringify({events,samples,errors},null,2));await browser.close()}
