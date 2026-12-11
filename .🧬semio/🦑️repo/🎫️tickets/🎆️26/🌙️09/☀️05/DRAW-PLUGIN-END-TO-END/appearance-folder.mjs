/** 🎨️ Persists a real inspector fill through a folder reconnect and checks Sharp-decoded canvas pixels. */
import assert from "node:assert/strict";
import {existsSync,mkdirSync,readFileSync,statSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {chromium} from "playwright";
import Ajv from "ajv";
import {countPixels} from "./appearance-pixels.mjs";

const fixture=JSON.parse(readFileSync(new URL("./appearance-folder.json",import.meta.url),"utf8"));
const schema=JSON.parse(readFileSync(new URL("./appearance-folder.schema.json",import.meta.url),"utf8"));
const validate=new Ajv({strict:true,allErrors:true}).compile(schema);
assert(validate(fixture),JSON.stringify(validate.errors));
assert.deepEqual(fixture.rgb,[1,3,5].map(at=>parseInt(fixture.fill.slice(at,at+2),16)),"fixture RGB must match Inspector input");
const args=process.argv.slice(2),flag=name=>args[args.indexOf(name)+1];
for(const name of ["--serve","--locale","--output","--component-sha","--semantic-sha"])assert(args.includes(name)&&flag(name)&&!flag(name).startsWith("--"),`${name} required`);
assert(fixture.locales.includes(flag("--locale")),"explicit supported locale required");
for(const name of ["--component-sha","--semantic-sha"])assert(/^[0-9a-f]{64}$/.test(flag(name)),`${name} must be a SHA-256`);
const url=new URL(flag("--serve"));assert(["http:","https:"].includes(url.protocol)&&url.pathname==="/"&&!url.search&&!url.hash,"expected root origin");
const output=resolve(flag("--output")),folder=join(output,"document"),eventPath=join(folder,".semio","events.semio");
assert(join(folder,".semio","canonical-bootstrap.db").length<=256,"persistence path exceeds 256 characters");
assert(!existsSync(folder),"choose a fresh output folder");
mkdirSync(folder,{recursive:true});
url.searchParams.set("plugin","draw");
const report={url:url.href,locale:flag("--locale"),component:flag("--component-sha"),semantic:flag("--semantic-sha"),steps:[],errors:[],receipts:[]};
const save=()=>writeFileSync(join(output,"report.json"),JSON.stringify(report,null,2)+"\n");
const receiptUrl=new URL(["🔌️plugin-modules","🖍️draw","🧾️receipt.json"].map(encodeURIComponent).join("/"),url.origin);
async function receipt(stage){
 const response=await fetch(receiptUrl,{cache:"no-store",signal:AbortSignal.timeout(15000)});assert(response.ok,`receipt HTTP ${response.status}`);
 const value=await response.json();assert.equal(value.wasmSha256,report.component,"served component changed");assert.equal(value.semanticDescriptorSha256,report.semantic,"served semantic receipt changed");
 report.receipts.push({stage,wasmSha256:value.wasmSha256,semanticDescriptorSha256:value.semanticDescriptorSha256});save();
}
const browser=await chromium.launch({headless:true,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--enable-unsafe-webgpu"]});
const context=await browser.newContext({locale:report.locale,viewport:{width:1600,height:1000}});
const page=await context.newPage();
const fail=/typed-operation failed|guest fault|worker error|worker rejection|trapped|panicked|dispatch-failed|shell fault|retained surface render fault/i;
page.on("pageerror",error=>report.errors.push(`pageerror: ${error}`));
page.on("console",message=>{const text=message.text();if(message.type()==="error"||fail.test(text))report.errors.push(`${message.type()}: ${text.slice(0,600)}`)});
page.on("worker",worker=>worker.on("console",message=>{const text=message.text();if(message.type()==="error"||fail.test(text))report.errors.push(`worker ${message.type()}: ${text.slice(0,600)}`)}));
await page.routeWebSocket(address=>address.host===url.host&&address.searchParams.has("token"),()=>undefined);
await page.addInitScript(()=>{const Native=globalThis.Worker;globalThis.Worker=class extends Native{constructor(...args){super(...args);this.addEventListener("message",event=>{if(["worker-fault","trap"].includes(event.data?.kind))console.error("Draw guest fault",JSON.stringify(event.data));});this.addEventListener("error",event=>console.error("Draw worker error",event.message));this.addEventListener("messageerror",()=>console.error("Draw worker message error"));}}});
const surface=page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"]').first();
const canvas=surface.locator("canvas").first();
const status=page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
const engagement=page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();
const click=id=>page.locator(`[id="${id}"]`).first().click({timeout:15000});
const field=key=>page.locator(`[data-ui-node-key="drawing-inspector.${key}.input"]`).first();
const until=async(label,read,accept,timeout=60000)=>{const end=Date.now()+timeout;let last;while(Date.now()<end){assert.equal(report.errors.length,0,report.errors.join("\n"));last=await read();if(accept(last))return last;await delay(150)}throw Error(`${label}: last ${JSON.stringify(last)}`)};
const counts=async()=>{if(!(await status.isVisible()))await engagement.click({timeout:15000});await status.waitFor({state:"visible",timeout:15000});const m=(await status.innerText()).match(/(\d+) (?:layers?|Ebenen?) · (\d+) (?:selected|ausgewählt)/);return m?{layers:Number(m[1]),selected:Number(m[2])}:null};
const waitCounts=(layers,selected)=>until("layer and selection counts",counts,x=>x?.layers===layers&&(selected===undefined||x?.selected===selected),120000);
const panel=async id=>{const target=page.locator(`[data-slot="panel"][id="framework.panelTab.${id}"]`).first();if(!(await target.isVisible()))await click(id);await target.waitFor({state:"visible",timeout:15000})};
const sync=page.locator('[data-slot="panel"][id="framework.panelTab.s-sync-status"]').first();
const openFolder=async()=>{if(!(await sync.isVisible()))await click("s-sync-status");const utility=page.locator('[id="framework.sync.folder"]').first();if(!(await utility.isVisible()))await click("ui.utilities.group.sync");await utility.click({timeout:15000});await page.locator('[id="framework.sync.folder.path"]').waitFor({state:"visible",timeout:15000})};
const closeFolder=async()=>{await page.keyboard.press("Escape");if(await sync.isVisible())await click("s-sync-status");await sync.waitFor({state:"hidden",timeout:15000})};
const saved=()=>page.waitForFunction(()=>[...document.querySelectorAll("[data-semio-sync-status]")].some(e=>/(?:^|·)\s*(?:saved|gespeichert)(?:\s*·|$)/i.test(e.textContent??"")),undefined,{timeout:60000});
const bytes=()=>statSync(eventPath,{throwIfNoEntry:false})?.size??0;
const inspect=async()=>{await panel("framework.panel.artifact");const rows=page.locator('[role="treeitem"][id^="panel:framework.panel.artifact/"]:not([id*=".add."])');assert.equal(await rows.count(),1,"expected one authored rectangle");await rows.first().click({timeout:15000});await waitCounts(1,1);await panel("framework.panel.inspection");await field("name").waitFor({state:"visible",timeout:15000})};
const setField=async(key,value)=>{await field(key).fill(value);await field(key).press("Enter");await until(`inspector ${key}`,()=>field(key).inputValue(),x=>x===value)};
async function painted(stage){
 const png=await surface.screenshot();writeFileSync(join(output,`${stage}.png`),png);
 return countPixels(png,fixture.rgb,fixture.tolerance);
}
try{
 await receipt("before");
 await page.goto(url.href,{waitUntil:"domcontentloaded",timeout:60000});
 await page.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,undefined,{timeout:120000});
 assert.equal(await page.evaluate(()=>document.documentElement.dataset.semioOsReady),"draw");await canvas.waitFor({state:"visible",timeout:30000});
 const picker=page.locator('[id="playground.navbar.fixture"]').first();await picker.click({timeout:15000});
 await page.getByRole("option",{name:report.locale==="de"?"Leere Zeichnung":"Blank Drawing",exact:true}).click({timeout:15000});await waitCounts(0,0);
 await page.locator('[id^="framework.window."][id$=".utilityBar.unfold"]').first().click({timeout:15000});
 await page.locator('[id^="ui.utilities."][id$=".group.group:Drawing"]').first().click({timeout:15000});await click("shapeRect");
 const box=await canvas.boundingBox();assert(box&&box.width>0&&box.height>0,"visible canvas required");
 const [x0,y0]=fixture.gesture.from,[x1,y1]=fixture.gesture.to;
 await page.mouse.move(box.x+box.width*x0,box.y+box.height*y0);await page.mouse.down();await page.mouse.move(box.x+box.width*x1,box.y+box.height*y1,{steps:fixture.gesture.steps});await page.mouse.up();
 await waitCounts(1);await inspect();await setField("name",fixture.layerName);
 await openFolder();await page.locator('[id="framework.sync.folder.path"]').fill(folder);await page.getByRole("button",{name:/^(attach|verbinden)$/i}).click({timeout:15000});await page.locator('[id="framework.sync.folder.path"]').waitFor({state:"hidden",timeout:15000});
 await openFolder();await page.getByRole("button",{name:/^(detach|trennen)$/i}).waitFor({state:"visible",timeout:15000});await saved();await closeFolder();
 const before=await until("initial folder event log",bytes,x=>x>0);await inspect();assert.equal(await field("name").inputValue(),fixture.layerName);
 await setField("fillColor",fixture.fill);const after=await until("appearance event appended",bytes,x=>x>before);
 await openFolder();await saved();await closeFolder();await inspect();assert.equal(await field("fillColor").inputValue(),fixture.fill);
 const beforePixels=await until("appearance painted",()=>painted("before-reload"),n=>n>=fixture.minimumPixels,30000);
 report.steps.push({step:"saved",beforeEventBytes:before,afterEventBytes:after,fill:await field("fillColor").inputValue(),pixels:beforePixels});save();
 await page.reload({waitUntil:"domcontentloaded",timeout:60000});await page.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,undefined,{timeout:120000});assert.equal(await page.evaluate(()=>document.documentElement.dataset.semioOsReady),"draw");
 await click("s-folder-reconnect");await waitCounts(1);await openFolder();await page.getByRole("button",{name:/^(detach|trennen)$/i}).waitFor({state:"visible",timeout:15000});await saved();await closeFolder();
 await inspect();assert.equal(await field("name").inputValue(),fixture.layerName);assert.equal(await field("fillColor").inputValue(),fixture.fill);
 const afterPixels=await until("reconnected appearance painted",()=>painted("after-reload"),n=>n>=fixture.minimumPixels,30000);
 assert(bytes()>=after,"event log shrank after reconnect");assert.equal(report.errors.length,0,report.errors.join("\n"));
 report.steps.push({step:"reconnected",fill:await field("fillColor").inputValue(),pixels:afterPixels,eventLogBytes:bytes()});await receipt("after");report.ok=true;
}catch(error){report.failure=String(error?.stack??error);process.exitCode=1;await page.screenshot({path:join(output,"failure.png")}).catch(()=>undefined)}
finally{save();await browser.close()}
