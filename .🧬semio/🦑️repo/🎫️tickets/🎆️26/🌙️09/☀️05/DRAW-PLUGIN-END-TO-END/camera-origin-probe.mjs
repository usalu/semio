/** 🔍️ Identifies passive Canvas2d frame publications during example replacement. */
import { createRequire } from "node:module";
import { resolve } from "node:path";
const require = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const { chromium } = require("playwright");
const origin="http://127.0.0.1:49367/";
const receipt=await (await fetch(new URL("%F0%9F%94%8C%EF%B8%8Fplugin-modules/%F0%9F%96%8D%EF%B8%8Fdraw/%F0%9F%A7%BE%EF%B8%8Freceipt.json",origin))).json();
if(receipt.wasmSha256!=="ee9228131f445e04e40ffef3dfdc15992b8d4e8c81a9b71393055c5c7b222a6e")throw Error("component changed");
const browser=await chromium.launch({headless:true,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--enable-unsafe-webgpu"]});
try {
 const context=await browser.newContext({locale:"en",viewport:{width:1600,height:1000},serviceWorkers:"block"});
 const page=await context.newPage();
 await page.routeWebSocket(u=>u.host===new URL(origin).host&&u.searchParams.has("token"),()=>{});
 await page.route("**/*",async route=>{ const u=decodeURIComponent(route.request().url()); if(!u.includes("Canvas2dHost")||!u.includes("layers-session")) return route.continue(); const response=await route.fetch(); let body=await response.text(); let n=0; body=body.replace(/this\.onCameraChange\(camera\)/g,()=>{n++;return "(console.log(\"[CAMERA] passive-frame\",JSON.stringify(camera)),this.onCameraChange(camera))"}); console.log("instrument framing",n,u); await route.fulfill({response,body}); });
 page.on("console",m=>{if(m.text().includes("[CAMERA]")||m.text().includes("input #"))console.log(Date.now(),m.text());});
 page.on("pageerror",e=>console.log("PAGEERROR",String(e)));
 await page.goto(origin+"?plugin=draw&lang=en",{waitUntil:"domcontentloaded",timeout:60000});
 await page.locator('[id="playground.navbar.fixture"]').getByText("Demo",{exact:true}).waitFor({timeout:90000});
 const toggle=page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();
 const status=page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
 if(!await status.isVisible())await toggle.click();
 await page.waitForFunction(()=>{const s=document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent;return /[1-9]\d* layers?/.test(s||"")},null,{timeout:90000});
 if(await status.isVisible())await toggle.click();
 const open=async id=>{const b=page.locator(`button[id="${id}"]`).first(); const p=page.locator(`[data-slot="panel"][id="framework.panelTab.${id}"]`).first(); if(!await p.isVisible())await b.click(); await p.waitFor();return p;};
 const a=await open("framework.panel.artifact"); await a.locator('[role="treeitem"][id="panel:framework.panel.artifact/emblem-orange"]').first().click();
 await open("framework.panel.inspection"); await open("framework.panel.catalogue"); await open("framework.panel.artifact");
 const picker=page.locator('[id="playground.navbar.fixture"]').first(); await picker.click(); await page.getByRole("option",{name:"Blank Drawing",exact:true}).click(); console.log("[CAMERA] clicked blank");
 await page.waitForTimeout(30000);
}finally{await browser.close()}
