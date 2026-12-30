/** ⏱️ Measures paired text queries against identical IFC populations. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { chromium,type Page } from "playwright";
import { join,resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";

const directory=resolve(import.meta.dirname,"🗑️generated"),input=await readFile(join(directory,"ifc-type-search-original.ifc"));
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);
const candidates=await Promise.all(process.argv.slice(2).map(async entry=>{
  const [name,pin]=entry.split(":");
  const path=join(directory,name!);
  assert.equal((await inspectStandaloneIfcPages(path)).sha256,pin);
  return {pin,...await serveStaticSite(path)};
}));
assert.equal(candidates.length,2);
const browser=await chromium.launch();
const sample=(page:Page)=>page.evaluate(async()=>{
  const input=document.querySelector<HTMLInputElement>("#entity-search")!;
  const status=document.querySelector("#search-result")!;
  const run=(query:string,total:number)=>new Promise<number>((resolve,reject)=>{
    const start=performance.now();
    const observer=new MutationObserver(()=>{
      if(status.textContent?.endsWith(" / "+total)){
        clearTimeout(deadline);
        observer.disconnect();
        resolve(performance.now()-start);
      }
    });
    const deadline=setTimeout(()=>{observer.disconnect();reject(Error("Query did not settle"));},15000);
    observer.observe(status,{childList:true,characterData:true,subtree:true});
    input.value=query;
    input.dispatchEvent(new Event("input",{bubbles:true}));
  });
  return {type:await run("ifcgroup",6144),name:await run("A\u0308nderung",33)};
});
try{
  const pages=await Promise.all(candidates.map(async candidate=>{
    const page=await browser.newPage();
    await page.goto(candidate.origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles({name:"search.ifc",mimeType:"application/x-ifc",buffer:input});
    await page.locator("#entity").selectOption("16");
    await sample(page);
    return page;
  }));
  const records=[];
  for(let trial=0;trial<8;trial++){
    for(const index of trial%2?[1,0]:[0,1]){
      const page=pages[index]!;
      await page.bringToFront();
      records.push({trial,index,...await sample(page)});
    }
  }
  console.log(JSON.stringify({pins:candidates.map(candidate=>candidate.pin),samples:records}));
}finally{await browser.close();await Promise.all(candidates.map(candidate=>closeStaticSite(candidate.server)));}
