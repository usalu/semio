/** ⌨️ Verifies focus after the progressive viewport Stop control is hidden. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {makeIfcLargePreviewFixture} from "./ifc-large-preview-fixture.ts";

const directory=process.env.IFC_POC_TEST_DIR;
if(!directory)throw Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

test("progressive viewport restores focus only when Stop owns it",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory)),browser=await chromium.launch();
  try{
    const page=await browser.newPage();
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.waitForFunction(()=>typeof document.querySelector<HTMLInputElement>("#file")?.onchange==="function");
    const controls=page.locator("#frame-controls"),canvas=page.locator("#view");
    const active=()=>page.evaluate(()=>document.activeElement?.id||document.activeElement?.tagName);
    await page.evaluate(()=>{
      const panel=document.querySelector<HTMLElement>("#frame-controls")!,stop=document.querySelector<HTMLButtonElement>("#frame-stop")!;
      const observer=new MutationObserver(()=>{
        const mode=panel.dataset.testFocus;
        if(panel.hidden||!mode||panel.dataset.testSeen===mode)return;
        stop.focus();
        panel.dataset.testSeen=mode;
        panel.dataset.testBefore=document.activeElement?.id;
        if(mode==="stop")stop.click();
        if(mode==="away")document.querySelector<HTMLSelectElement>("#language")!.focus();
      });
      observer.observe(panel,{attributes:true,attributeFilter:["hidden"]});
    });
    const mode=async(value:string)=>{
      await controls.evaluate((panel:HTMLElement,kind)=>{panel.dataset.testFocus=kind;},value);
      return async()=>{
        await page.waitForFunction(kind=>document.querySelector<HTMLElement>("#frame-controls")?.dataset.testSeen===kind,value);
        await controls.waitFor({state:"hidden"});
        expect(await controls.getAttribute("data-test-before")).toBe("frame-stop");
      };
    };
    const stopped=await mode("stop");
    await page.locator("#file").setInputFiles({name:"many-beams.ifc",mimeType:"application/x-ifc",buffer:await makeIfcLargePreviewFixture()});
    await stopped();
    expect(await active()).toBe("view");
    const finished=await mode("finish");
    await page.locator("#left").click();
    await finished();
    expect(await active()).toBe("view");
    expect(await canvas.evaluate((surface:HTMLCanvasElement)=>surface.toDataURL())).toMatch(/^data:image\/png/);
    const moved=await mode("away");
    await page.locator("#right").click();
    await moved();
    expect(await active()).toBe("language");
  }finally{await browser.close();await closeStaticSite(server);}
},120000);
