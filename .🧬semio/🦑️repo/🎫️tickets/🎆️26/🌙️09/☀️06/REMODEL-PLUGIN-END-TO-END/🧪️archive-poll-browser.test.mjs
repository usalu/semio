import { test, expect } from "bun:test";
import { chromium, webkit } from "playwright";
import { build } from "esbuild";

const source = "🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🟦️.ts";
for (const [name, engine] of [["chromium", chromium], ["webkit", webkit]]) test(`${name}: actual archive polling uses a worker and cancellation settles`, async () => {
  const bundle = await build({entryPoints:[source],bundle:true,write:false,format:"iife",globalName:"archiveHost",platform:"browser",logLevel:"silent"});
  const browser = await engine.launch();
  try {
    const context=await browser.newContext(), page=await context.newPage();
    await page.setContent("<!doctype html><title>archive timer</title>");
    await page.evaluate(() => {const Original=Worker; window.__timerPosts=[]; window.Worker=class extends Original {postMessage(data,...rest){window.__timerPosts.push(data); return super.postMessage(data,...rest);}};});
    await page.addScriptTag({content:bundle.outputFiles[0].text});
    const result=await page.evaluate(async () => {
      const controller=new AbortController(), signal=controller.signal, add=signal.addEventListener.bind(signal), remove=signal.removeEventListener.bind(signal); let listeners=0, completed=0;
      signal.addEventListener=(type,fn,opts)=>{if(type==="abort") listeners++; add(type,fn,opts);};
      signal.removeEventListener=(type,fn,opts)=>{if(type==="abort") listeners--; remove(type,fn,opts);};
      const start=performance.now(), pending=archiveHost.nextArchivePollTurnV1(false,signal).then(()=>completed++); controller.abort(); await pending; const elapsed=performance.now()-start;
      await new Promise(resolve=>setTimeout(resolve,80));
      await archiveHost.nextArchivePollTurnV1(true,new AbortController().signal);
      await archiveHost.nextArchivePollTurnV1(false,new AbortController().signal);
      return {elapsed,listeners,completed,posts:window.__timerPosts,visibility:document.visibilityState};
    });
    expect(result.posts.map(x=>x.ms)).toEqual([32,0,32]); expect(result.listeners).toBe(0); expect(result.completed).toBe(1); expect(result.elapsed).toBeLessThan(1000);
    const background=await context.newPage(); await background.bringToFront();
    const visibility=await page.evaluate(()=>document.visibilityState); console.log(`${name} observed prior tab visibility: ${visibility}; cancellation elapsed ${result.elapsed.toFixed(1)} ms`);
  } finally {await browser.close();}
},20000);
