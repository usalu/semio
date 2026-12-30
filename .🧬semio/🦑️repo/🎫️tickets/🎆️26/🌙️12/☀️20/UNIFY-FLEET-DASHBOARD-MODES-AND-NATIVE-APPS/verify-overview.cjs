const {chromium}=require("playwright"),assert=require("node:assert/strict"),fs=require("fs"),path=require("path");
(async()=>{
 const browser=await chromium.launch({channel:"chrome"});
 let step="load";const errors=[];
 try{
 const p=await browser.newPage({locale:"en",viewport:{width:1500,height:910}});
 p.on("pageerror",e=>errors.push(e.name+" "+e.message.substring(0,65)));
 p.setDefaultTimeout(12000);
 await p.goto("http://127.0.0.1:7820/#view=codebase");
 await p.evaluate(key=>sessionStorage.setItem("fleet-token",key),fs.readFileSync(".cache/dashboard/access","utf8").trim());
 await p.reload();
 await p.locator(".ovTotals").waitFor({timeout:45000});
 const shot=async label=>p.screenshot({path:path.join(__dirname,'🗑️generated',label+'.png')});
 await shot("work");
 const totals=await p.evaluate(()=>({workers:document.querySelectorAll("[data-grid=ovWorkers] tbody tr").length,states:[...document.querySelectorAll(".ovTotals b")].map(b=>b.textContent),projects:cbData.projects.length,groups:document.querySelectorAll(".ovAreaList .ovArea").length}));
 console.log(totals);assert(totals.workers&&totals.groups);
 assert.equal(totals.states.slice(-3).reduce((s,c)=>s+Number(c.replace(/\D/g,'')),0),totals.projects);
 step="worker";
 await p.locator('[data-ov-worker]').first().click();await p.locator(".ovDetail").waitFor();
 await p.locator('.ovDetail [data-ov-tab=builds]').click();
 assert(await p.locator('[data-cb-field=worker]').inputValue());
 const back=()=>p.locator('[data-cb-tab=cbOverview]').click();
 await back();
 step="filters";
 await p.locator('[data-ov-search]').fill('nonexistent-worker-test');await p.locator('.ovWorkers .cbNote').first().getByText("No matches").waitFor({timeout:2500}).catch(()=>{});
 assert.equal(await p.locator('.ovWorkers [data-ov-worker]').count(),0);
 await p.locator('.ovFilters [data-ov-filter]').click();
 await p.locator('.ovWorkers [data-ov-worker]').first().waitFor();
 step="area";
 await p.locator(".ovAreaList [data-ov-path]").first().click();
 assert((await p.locator(".ovAreas .cbLinks [data-ov-path]").count())>=2);
 await p.locator(".ovAreaList [data-ov-state]:enabled").first().click();
 assert(await p.locator('[data-cb-field=status]').inputValue());
 await p.locator("[data-grid=packages] [data-cb-inspect]").first().click();
 await p.locator("#cbInspector").getByText("Inputs changed",{exact:true}).waitFor();
 await back();
 step="freshness";
 for(const status of ["stale","current","unknown"]){
   const tile=p.locator('.ovTotals [data-ov-state="'+status+'"]');
   if((await tile.locator("b").innerText())==="0")continue;
   await tile.click();
   assert.equal(await p.locator('[data-cb-field=status]').inputValue(),status);
   assert(await p.locator("[data-grid=packages] tbody [data-tone]").evaluateAll((els,status)=>els.length>0&&els.every(el=>el.dataset.tone===status),status));
   await back();
 }
 step="mobile";
 await p.setViewportSize({width:390,height:844});await p.locator("#language").selectOption("de");
 await p.locator(".ovTotals").waitFor();await shot("work-phone");
 assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
 assert.equal(errors.length,0);console.log("Overview passed");
 }catch(e){console.error("failure",step,e.name,errors);process.exitCode=1}finally{await browser.close()}
})();
