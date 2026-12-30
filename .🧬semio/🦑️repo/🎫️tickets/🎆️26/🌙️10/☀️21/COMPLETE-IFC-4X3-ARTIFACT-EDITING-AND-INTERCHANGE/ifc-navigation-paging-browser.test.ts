import { expect,test } from "bun:test";
import { readFile,writeFile } from "node:fs/promises";
import { chromium } from "playwright";
import { join,resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";
import vector from "./ifc-navigation-paging-cases.json";

const directory=process.env.IFC_POC_TEST_DIR!, pin=process.env.IFC_POC_TEST_MANIFEST!;
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("search and spatial navigation hand focus to enabled results at a page boundary",async()=>{
  expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const sample=await readFile(join(directory,"wall.ifc"),"utf8"), tail=sample.lastIndexOf("ENDSEC;");
    const guid=(id:number)=>String(id).padStart(22,"0");
    const groups=Array.from({length:vector.search.total},(_,i)=>vector.search.start+i);
    const storeys=Array.from({length:vector.spatial.total},(_,i)=>vector.spatial.start+i);
    const rows=[
      ...groups.map(id=>"#"+id+"=IFCGROUP('"+guid(id)+"',$,'Paged group "+id+"',$,$);"),
      ...storeys.map(id=>"#"+id+"=IFCBUILDINGSTOREY('"+guid(id)+"',$,'Paged storey "+id+"',$,$,$,$,$,.ELEMENT.,$);"),
      "#30=IFCRELAGGREGATES('"+guid(30)+"',$,$,$,#8,("+storeys.map(id=>"#"+id).join(",")+"));",
    ];
    const source=Buffer.from(sample.slice(0,tail)+rows.join("\n")+"\n"+sample.slice(tail));
    await page.locator("#file").setInputFiles({name:"navigation-paging.ifc",mimeType:"application/x-ifc",buffer:source});
    const entity=page.locator("#entity"),focused=()=>page.evaluate(()=>document.activeElement?.id);
    await entity.selectOption("16");
    const search=page.locator("#entity-search"),snext=page.locator("#search-next"),sprev=page.locator("#search-previous");
    await search.fill("Paged group");
    await snext.waitFor({state:"visible"});
    expect(await page.locator("#search-result").textContent()).toBe("1–256 / 513");
    await snext.press("Enter");
    expect(await focused()).toBe("search-next");
    await snext.press("Enter");
    expect(await snext.isDisabled()).toBe(true);
    expect(await focused()).toBe("entity");
    expect(await page.locator("#search-result").textContent()).toBe("513 / 513");
    expect(await entity.inputValue()).toBe("16");
    expect(await entity.locator('option[value="1512"]').count()).toBe(1);
    await sprev.press("Enter");
    expect(await focused()).toBe("search-previous");
    await sprev.press("Enter");
    expect(await sprev.isDisabled()).toBe(true);
    expect(await focused()).toBe("entity");
    await page.locator("#spatial-open").click();
    await page.locator('[data-spatial-open="8"]').click();
    expect(await page.locator("#spatial-page").textContent()).toBe("1–64 / 129");
    const next=page.locator("#spatial-next"),prev=page.locator("#spatial-previous");
    await next.press("Enter");
    expect(await focused()).toBe("spatial-next");
    await next.press("Enter");
    expect(await next.isDisabled()).toBe(true);
    expect(await focused()).toBe("spatial-title");
    expect(await page.locator('[data-spatial-select="2128"]').count()).toBe(1);
    await prev.press("Enter");
    expect(await focused()).toBe("spatial-previous");
    await prev.press("Enter");
    expect(await prev.isDisabled()).toBe(true);
    expect(await focused()).toBe("spatial-title");
    expect(await page.locator('[data-spatial-select="2000"]').count()).toBe(1);
    expect(await entity.inputValue()).toBe("16");
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(source);
    if(process.env.IFC_PAGING_CAPTURE)await writeFile(join(process.env.IFC_PAGING_CAPTURE,"ifc-navigation-paging-original.ifc"),source);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
