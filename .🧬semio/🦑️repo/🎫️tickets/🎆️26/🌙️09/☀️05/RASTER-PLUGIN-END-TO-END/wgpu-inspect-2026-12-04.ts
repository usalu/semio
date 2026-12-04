import { chromium } from "playwright";
import { join } from "node:path";
import { mkdir } from "node:fs/promises";
const output = join(import.meta.dir, "🗑️generated");
await mkdir(output, { recursive: true });
const browser = await chromium.launch({headless:true,args:["--enable-unsafe-webgpu","--ignore-gpu-blocklist"]});
try {
 const page = await browser.newPage({viewport:{width:1600,height:1050},locale:"en-US"});
 await page.addInitScript(() => { const Native=Worker; window.Worker=class extends Native { constructor(url:string|URL,options?:WorkerOptions){super(url,options); this.addEventListener("message",event=>{if(event.data?.kind==="fault"){const f=event.data.originalFailure; console.log("WGPU_ORIGINAL_FAULT",JSON.stringify({...event.data,originalFailure:f?{...f,bytes:Array.from(f.bytes??[])}:null}));}}); } }; });
 const errors:string[]=[]; page.on("pageerror",e=>errors.push(e.message)); page.on("console",m=>{if(m.type()==="error" || m.text().includes("WGPU_ORIGINAL_FAULT")) errors.push(m.text())});
 await page.goto("http://127.0.0.1:6160/?plugin=raster",{waitUntil:"domcontentloaded"});
 await page.waitForSelector("[data-semio-os-ready],[data-semio-os-error]",{state:"attached",timeout:120000});
 await page.waitForTimeout(5000);
 console.log(JSON.stringify({title:await page.title(),body:(await page.locator("body").innerText()).slice(0,8000),html:(await page.locator("body").innerHTML()).slice(0,12000),canvas:await page.locator("canvas").count(),errors},null,2));
} finally { await browser.close(); }
