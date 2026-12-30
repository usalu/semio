import { expect,test } from "bun:test";
import { readFile,writeFile } from "node:fs/promises";
import { chromium } from "playwright";
import { join,resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";
import vector from "./ifc-type-search-work-cases.json";

const directory=process.env.IFC_POC_TEST_DIR!, pin=process.env.IFC_POC_TEST_MANIFEST!;
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("large IFC text search checks repeated type names once per query",async()=>{
  expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    await page.addInitScript(()=>{
      const state={types:0};
      Object.assign(window,{ifcTypeSearch:state});
      const lower=String.prototype.toLocaleLowerCase;
      String.prototype.toLocaleLowerCase=function(locales){
        if(String(this)==="IFCGROUP"||String(this)==="IFCWALL")state.types++;
        return lower.call(this,locales);
      };
    });
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor({state:"visible"});
    const sample=await readFile(join(directory,"wall.ifc"),"utf8"), tail=sample.lastIndexOf("ENDSEC;");
    const records=Array.from({length:vector.total},(_,index)=>{
      const id=index+1000, guid=String(id).padStart(22,"0"), name=index<vector.named?"Bim \\X2\\00C4\\X0\\nderung "+id:"Model group "+id;
      return "#"+id+"=IFCGROUP('"+guid+"',$,'"+name+"',$,$);";
    });
    const source=Buffer.from(sample.slice(0,tail)+records.join("\n")+"\n"+sample.slice(tail));
    await page.locator("#file").setInputFiles({name:"type-search.ifc",mimeType:"application/x-ifc",buffer:source});
    const entity=page.locator("#entity"),search=page.locator("#entity-search");
    await entity.selectOption("16");
    const count=async(reset=false)=>page.evaluate(clear=>{
      const state=(window as unknown as {ifcTypeSearch:{types:number}}).ifcTypeSearch;
      const previous=state.types;
      if(clear)state.types=0;
      return previous;
    },reset);
    const query=async(value:string,total:number)=>{
      await search.fill(value);
      await page.waitForFunction(count=>document.querySelector("#search-result")?.textContent?.endsWith(" / "+count),total);
      expect(await entity.inputValue()).toBe("16");
    };
    await count(true);
    await query("ifcgroup",vector.total);
    const typeWork=await count(true);
    await query("A\u0308nderung",vector.named);
    const mixedWork=await count();
    console.log(JSON.stringify({entities:vector.total,typeWork,mixedWork}));
    expect(typeWork).toBe(vector.types);
    expect(mixedWork).toBe(vector.types);
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(source);
    if(process.env.IFC_SEARCH_CAPTURE)await writeFile(join(process.env.IFC_SEARCH_CAPTURE,"ifc-type-search-original.ifc"),source);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
