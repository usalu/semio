import {createRequire} from "node:module";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const ticket=dirname(fileURLToPath(import.meta.url));
const repo=ticket.slice(0,ticket.indexOf("/.🧬semio/"));
process.env.PLAYWRIGHT_BROWSERS_PATH=join(repo,".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const {chromium}=createRequire(join(repo,"package.json"))("@playwright/test");
const browser=await chromium.launch({headless:true,channel:"chromium",args:["--use-angle=swiftshader","--enable-unsafe-swiftshader"]});
const context=await browser.newContext({viewport:{width:1440,height:900},locale:"en-US"});
const page=await context.newPage();
const errors=[];page.on("pageerror",e=>errors.push(String(e)));page.on("console",m=>{if(m.type()==="error")errors.push(m.text())});
try{
 await page.goto("http://127.0.0.1:51822/",{timeout:120000});
 const button=page.locator('[id$="remodeling-model.import-video"]').first();
 const [chooser]=await Promise.all([page.waitForEvent("filechooser",{timeout:90000}),button.click({timeout:90000})]);
 await chooser.setFiles(join(ticket,"🗑️generated/34-video-balanced/synthetic-capture.m4v"));
 await page.locator('[id$="remodeling-run.create"]').first().waitFor({state:"visible",timeout:240000});
 await page.waitForFunction(()=>!document.querySelector("[data-semio-import-band]")&&!!document.querySelector('[data-semio-browser-documents="saved"]'),null,{timeout:600000});
 const fast=page.locator('[id$="remodeling-run.preset.fast"]').first();
 const before=await fast.innerText();await fast.click();
 await page.waitForFunction(()=>document.querySelector('[id$="remodeling-run.preset.fast"]')?.textContent?.includes("✓"),null,{timeout:30000});
 console.log(JSON.stringify({before,after:await fast.innerText(),body:(await page.locator("body").innerText()).slice(-1800),errors}));
 await page.screenshot({path:join(ticket,"🗑️generated/34-fast-settled.png")});
} finally {await browser.close()}
