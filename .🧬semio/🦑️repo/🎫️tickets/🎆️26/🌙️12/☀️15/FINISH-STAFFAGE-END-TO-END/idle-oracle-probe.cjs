const { chromium } = require(require.resolve("playwright", { paths: [process.cwd()] }));
(async () => {
 const b = await chromium.launch({channel: "chrome", args: ["--disable-crash-reporter", "--disable-crashpad", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"]});
 const c = await b.newContext({viewport:{width:1440,height:900},locale:"fr-FR"}); const p = await c.newPage();
 await p.goto(process.argv[2] || "http://127.0.0.1:18765/", {waitUntil:"domcontentloaded"});
 await p.getByRole("button", {name:"English",exact:true}).click(); await p.waitForFunction(() => document.documentElement.lang === "en"); await p.reload({waitUntil:"domcontentloaded"}); await p.locator("[data-frieze] svg").first().waitFor({state:"attached",timeout:180000});
 await p.evaluate(() => { const s = {longest:0,idle:0,mutated:new Set()}; new PerformanceObserver(l => {for(const e of l.getEntries()) s.longest=Math.max(s.longest,e.duration)}).observe({type:"longtask"}); const loop=()=>requestIdleCallback(()=>{s.idle++;loop()});loop();new MutationObserver(rs=>{for(const r of rs){const e=(r.target instanceof Element?r.target:r.target.parentElement)?.closest("[data-preview-state]");if(e)s.mutated.add(e)}}).observe(document.body,{subtree:true,childList:true});window.__probe=()=>({longest:s.longest,idle:s.idle,mutated:s.mutated.size,previews:document.querySelectorAll("[data-preview-state]").length,nodes:document.querySelectorAll("*").length}) });
 await p.waitForTimeout(40000); console.log(JSON.stringify(await p.evaluate(()=>window.__probe()))); await b.close();
})().catch(e=>{console.error(e);process.exitCode=1});
