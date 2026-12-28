import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
const root = new URL("./🗑️generated/", import.meta.url);
const fixture = JSON.parse(await readFile("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.json","utf8"));
const browser=await chromium.launch({headless:true,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--enable-unsafe-webgpu"]});
try {
 const page=await browser.newPage({locale:"en",viewport:{width:1600,height:1000}});
 await page.routeWebSocket(u=>u.host==="127.0.0.1:6068"&&u.searchParams.has("token"),()=>{});
 await page.goto("http://127.0.0.1:6068/?plugin=draw",{waitUntil:"domcontentloaded"});
 await page.waitForFunction(()=>document.documentElement.dataset.semioOsReady,{timeout:90000});
 const surface=page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"]').first(), canvas=surface.locator("canvas").first();await canvas.waitFor({state:"visible",timeout:30000});
 const mod=process.platform==="darwin"?"Meta":"Control";const key=async v=>{await surface.focus();await page.keyboard.press(v)},shot=async name=>{await key(mod+"+Shift+a");await page.mouse.move(2,2);await page.waitForTimeout(500);await writeFile(new URL(name+".png",root),await canvas.screenshot());const data=await canvas.evaluate(c=>c.toDataURL());await writeFile(new URL(name+"-raw.png",root),Buffer.from(data.split(",")[1],"base64"));};
 await page.waitForTimeout(1500);await shot("rect-before");await key("r");const box=await canvas.boundingBox(),[a,b]=fixture.shapes.first;const point=p=>[box.x+box.width*p[0],box.y+box.height*p[1]];await page.mouse.move(...point(a));await page.mouse.down();await page.mouse.move(...point(b),{steps:12});await page.mouse.up();await page.waitForTimeout(1000);await shot("rect-after");await page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click();await page.locator('button[id="framework.panel.artifact"]').first().click();const row=page.locator('[data-slot="panel"][id="framework.panelTab.framework.panel.artifact"] [role="treeitem"][data-tree-row-kind="leaf"]').first();await row.click({position:{x:50,y:10}});await page.waitForTimeout(2000);console.log("layer single click",await page.locator('[id="drawing-composite"] [data-slot="engagement-status"]').textContent());await key(mod+"+Shift+a");await page.waitForTimeout(500);await key(mod+"+z");for(const [name,delay] of [["undo-1",200],["undo-2",1500],["undo-3",4000]]){await page.waitForTimeout(delay);await shot(name);console.log(name,await page.evaluate(()=>[ [120,800],[800,900],[1300,900] ].map(([x,y])=>document.elementsFromPoint(x,y).slice(0,5).map(e=>[e.tagName,e.id,e.getAttribute("data-slot"),e.className]))));}
} finally {await browser.close()}
