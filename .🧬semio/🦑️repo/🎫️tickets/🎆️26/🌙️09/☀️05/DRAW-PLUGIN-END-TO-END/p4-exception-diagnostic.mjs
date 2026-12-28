import { chromium } from "playwright";
import { writeFile } from "node:fs/promises";
const browser = await chromium.launch({channel:"chrome",headless:true,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--enable-unsafe-webgpu"]});
try {
 const page=await browser.newPage({locale:"en",viewport:{width:320,height:844},isMobile:true,hasTouch:true});
 const cdp=await page.context().newCDPSession(page), scripts=new Map(), failures=[];
 await cdp.send("Debugger.enable");
 cdp.on("Debugger.scriptParsed", event => scripts.set(event.scriptId,event.url));
 cdp.on("Debugger.paused", event => { const description=event.data?.description ?? event.data?.value ?? ""; if(String(description).includes("is not iterable")) failures.push({reason:event.reason,description,frames:event.callFrames.map(frame=>({functionName:frame.functionName,url:frame.url || scripts.get(frame.location.scriptId),line:frame.location.lineNumber+1,column:frame.location.columnNumber+1}))}); void cdp.send("Debugger.resume").catch(()=>{}); });
 await cdp.send("Debugger.setPauseOnExceptions",{state:"all"});
 await page.goto("http://127.0.0.1:6081/",{waitUntil:"domcontentloaded"}); await page.waitForTimeout(15000);
 await writeFile(new URL("./🗑️generated/p4-exception-diagnostic.json",import.meta.url),JSON.stringify(failures,null,2)); console.log(JSON.stringify(failures,null,2));
} finally { await browser.close(); }
