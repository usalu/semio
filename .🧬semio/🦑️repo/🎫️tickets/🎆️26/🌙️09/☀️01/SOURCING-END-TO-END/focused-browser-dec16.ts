import { chromium, session, awaitBeacon, dismissIntroduction, join, writeFile } from "./journey-kit.ts";
const browser=await chromium.launch();
const s=await session(browser,"en");
const requests:string[]=[]; const trace:string[]=[]; const responses:any[]=[]; s.page.on("console", m=>trace.push(m.type()+": "+m.text())); s.page.on("worker", w=>trace.push("worker: "+w.url())); s.page.on("response", r=>{if(/sourcing|wasm|plugin-modules/i.test(r.url()))responses.push({url:r.url(),status:r.status(),headers:r.headers()})});
s.page.on("requestfailed", r=>requests.push(r.url()+" "+r.failure()?.errorText));
s.page.on("response", r=>{if(r.status()>=400)requests.push(r.status()+" "+r.url())});
try {
 
 await s.page.goto(process.env.SOURCING_URL??"http://127.0.0.1:6081/",{waitUntil:"commit",timeout:60000});
 const beacon=await awaitBeacon(s.page,Date.now()+180000);
 await dismissIntroduction(s.page); await s.settle(3000);
 const windows=await s.page.getByRole("tabpanel").allInnerTexts();
 const rows=await s.names(s.pool());
 const canvas=await s.page.locator("canvas").count();
 await s.shot("focused");
 const globals=await s.page.evaluate(()=>Object.keys(window).filter(x=>/semio|actor|plugin|debug/i.test(x)).map(k=>({key:k,type:typeof (window as any)[k], value:typeof (window as any)[k]==="string"?(window as any)[k]:undefined})));  const measures=await s.page.evaluate(()=>performance.getEntriesByType("measure").filter(x=>x.name.startsWith("semio.hop.")).map(x=>({name:x.name,duration:x.duration,detail:(x as PerformanceMeasure).detail}))); const marks=await s.page.evaluate(()=>performance.getEntriesByType("mark").map(x=>({name:x.name,startTime:x.startTime})));  const result={beacon,windows,rows,canvas,faults:s.faults,requests,trace,responses,globals,measures,marks};
 await writeFile(join(process.env.JOURNEY_ARTIFACTS!,"focused.json"),JSON.stringify(result,null,2));
 console.log(JSON.stringify(result));
 process.exitCode=beacon?.startsWith("ready")&&rows.length>0&&canvas>0&&s.faults.length===0?0:1;
}finally{await s.context.close();await browser.close()}
