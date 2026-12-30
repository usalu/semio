/** ⌨️ Native material navigation restores the parent row, page, and keyboard focus. */
import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const fixture=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🔲️ceilings/🔲️ceilings.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

for(const probe of [{name:"original",layer:"39",page:1,width:390,height:844},{name:"paged derivative",layer:"900048",page:2,width:320,height:720}]){
  test(probe.name+" layer Back restores the activated row and page",async()=>{
    const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
    try{
      const original=await readFile(fixture,"utf8");
      let source=original;
      if(probe.page===2){
        const ids=Array.from({length:52},(_,i)=>900000+i);
        const layers=ids.map(id=>`#${id}=IFCMATERIALLAYER(#8,0.0125,$,$,$,'Layer ${id}',$);`).join("\n");
        const anchor="#40=IFCMATERIALLAYERSET((#38,#39),'Board on wool',$);";
        expect(source.split(anchor)).toHaveLength(2);
        source=source.replace(anchor,`#40=IFCMATERIALLAYERSET((#38,#39,${ids.map(id=>"#"+id).join(",")}),'Board on wool',$);`);
        const end=source.lastIndexOf("ENDSEC;");
        source=source.slice(0,end)+layers+"\n"+source.slice(end);
      }
      const page=await browser.newPage({viewport:{width:probe.width,height:probe.height},acceptDownloads:true});
      page.setDefaultTimeout(7500);
      await page.goto(origin);
      await page.addScriptTag({path:createRequire(import.meta.url).resolve("axe-core")});
      await page.locator("#language").selectOption("de");
      await page.locator("#file:visible").setInputFiles({name:"ceiling.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});
      await page.locator("#entity-search:enabled").fill("99");
      await page.locator('#entity option[value="99"]').waitFor({state:"attached"});
      await page.locator("#entity").selectOption("99");
      await page.locator("#inspect-materials").press("Enter");
      const row=(id:string)=>page.locator(`#material-rows button[data-material-id="${id}"]`);
      await row("100").press("Enter");
      await row("40").press("Enter");
      if(probe.page===2){
        await page.locator("#material-next").press("Enter");
        expect(await page.evaluate(()=>document.activeElement?.id)).toBe("material-title");
        await page.keyboard.press("Tab");
        expect(await page.evaluate(()=>document.activeElement?.id)).toBe("material-back");
        await page.keyboard.press("Tab");
        expect(await page.evaluate(()=>document.activeElement?.getAttribute("data-material-id"))).toBe("900046");
        await page.locator("#material-previous").press("Enter");
        expect(await page.evaluate(()=>document.activeElement?.id)).toBe("material-title");
        await page.keyboard.press("Tab");
        await page.keyboard.press("Tab");
        expect(await page.evaluate(()=>document.activeElement?.getAttribute("data-material-id"))).toBe("38");
        await page.locator("#material-next").press("Enter");
      }
      await row(probe.layer).press("Enter");
      expect(await page.evaluate(()=>document.activeElement?.id)).toBe("material-title");
      await page.keyboard.press("Tab");
      expect(await page.evaluate(()=>document.activeElement?.id)).toBe("material-back");
      await page.keyboard.press("Enter");
      expect(await page.evaluate(()=>document.activeElement?.getAttribute("data-material-id"))).toBe(probe.layer);
      expect(await row(probe.layer).isVisible()).toBe(true);
      expect(await row(probe.layer).evaluate(element=>{const box=element.getBoundingClientRect();return box.top>=0&&box.bottom<=innerHeight;})).toBe(true);
      expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBe(probe.width);
      const violations=await page.evaluate(async()=>(await (window as any).axe.run()).violations.map(({id,nodes})=>[id,nodes.map(node=>node.target)]));
      expect(violations).toEqual([]);
      const [asset]=await Promise.all([page.waitForEvent("download"),page.locator("#export").press("Enter")]);
      expect(await readFile(await asset.path(),"utf8")).toBe(source);
    }finally{await browser.close();await closeStaticSite(server);}
  },60000);
}
