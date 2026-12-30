const {chromium}=require("playwright");
const fs=require("node:fs"), assert=require("node:assert/strict");
(async()=>{
 const browser=await chromium.launch({channel:"chrome"});
 try {
 const p=await browser.newPage({locale:"en", viewport:{width:1250,height:755}});
 p.setDefaultTimeout(5000);
 const errors=[];
 p.on("pageerror", e=>errors.push(e.message));
 p.on("response",response=>{if(!response.ok()) errors.push(new URL(response.url()).pathname)});
 await p.goto("http://127.0.0.1:7820/#token="+fs.readFileSync(".cache/dashboard/access","utf8").trim());
 await p.waitForSelector(".chart polyline[points]",{state:"attached"});
 await p.evaluate(()=>document.fonts.ready);
 const capture=async name=>{
   assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth && document.querySelector("#main").scrollWidth<=innerWidth),true);
   await p.screenshot({path:__dirname+"/🗑️generated/live-"+name+".png"});
 };
 await capture("home");
 assert.ok(await p.evaluate(()=>document.querySelector("#main").scrollHeight<=document.querySelector("#main").clientHeight+1 &&
   document.querySelector(".workspace caption").getBoundingClientRect().bottom < innerHeight));
 const box=await p.locator(".divider").boundingBox();
 await p.mouse.move(box.x+3,box.y+40);
 await p.mouse.down();
 await p.mouse.move(box.x-67,box.y+40);
 await p.mouse.up();
 assert.ok(await p.locator(".feed").evaluate(e=>e.clientWidth>350));
 for (const name of ["events","history","topology"]) {
   await p.locator('[data-view="'+name+'"]').first().click();
   await capture(name);
 }
 await p.locator(".nodes button").first().click();
 await capture("detail");
 await p.selectOption("#theme","dark");
 await p.selectOption("#language","de");
 await p.setViewportSize({width:390,height:844});
 await capture("small");
 assert.deepEqual(errors,[]);
 console.log("Live smoke passed");
 }finally{await browser.close()}
})().catch(error=>{console.error(error.message.split("#token")[0]);process.exitCode=1});
