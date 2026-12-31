/** ♿ Proves German measurement controls at a mobile viewport against independent accessibility rules. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {chromium,devices} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import spec from "./IFC4-INCH-MEASUREMENT-CASE.json";

test("German touch measurement buttons remain named, reachable and preserve native IFC",async()=>{
  const expected=process.env.IFC_POC_TEST_MANIFEST;
  if(expected)expect((await inventory()).sha256).toBe(expected);
  const bytes=await readFile(resolve(spec.fixture));
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const {defaultBrowserType:_,...touch}=devices["iPhone 13"];
    const page=await browser.newPage({...touch,acceptDownloads:true});
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles({name:"inch-column.ifc",mimeType:"application/x-ifc",buffer:bytes});
    await selectProduct(page,spec.product);
    await page.locator("#isolate:enabled").tap();
    await page.locator("#view-direction").selectOption("front");
    await page.locator("#fit:enabled").tap();
    await page.locator("#download-preview:enabled").waitFor();
    const view=page.locator("#view"),measure=page.getByRole("button",{name:"Abstand messen",exact:true});
    expect(await view.getAttribute("aria-keyshortcuts")).toBeNull();
    await measure.tap();
    expect(await view.getAttribute("aria-keyshortcuts")).toBe("Enter Escape");
    await page.locator("#surface-edges").tap();
    await page.locator("#measure-snap:enabled").tap();
    await page.locator("#download-preview:enabled").waitFor();
    await page.evaluate(()=>new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve()))));
    const next=page.getByRole("button",{name:"Nächster sichtbarer Eckpunkt",exact:true});
    const previous=page.getByRole("button",{name:"Vorheriger sichtbarer Eckpunkt",exact:true});
    const use=page.getByRole("button",{name:"Sichtbaren Eckpunkt verwenden",exact:true});
    expect(await view.getAttribute("aria-keyshortcuts")).toBe("Enter Escape V Shift+V");
    await next.tap();
    await page.waitForFunction(()=>document.querySelector("#measure-status")?.textContent?.includes("Sichtbarer Eckpunkt"));
    const first=await page.locator("#measure-status").textContent();
    await next.tap();
    await page.waitForFunction(expected=>document.querySelector("#measure-status")?.textContent!==expected,first);
    await previous.tap();
    await page.waitForFunction(expected=>document.querySelector("#measure-status")?.textContent===expected,first);
    await page.addScriptTag({path:resolve("node_modules/axe-core/axe.min.js")});
    const accessibility=await page.evaluate(async()=>{
      const scope=["#measure-vertex-previous","#measure-vertex-next","#measure-vertex-use","#measure-status"];
      const axe=(window as any).axe;
      const result=await axe.run({include:scope});
      const controls=scope.slice(0,3).map(id=>document.querySelector(id)!.getBoundingClientRect());
      return {violations:result.violations.map((v:any)=>v.id),controls:controls.map(r=>({left:r.left,right:r.right,height:r.height})),width:window.innerWidth,overflow:document.documentElement.scrollWidth>window.innerWidth};
    });
    expect(accessibility.violations).toEqual([]);
    expect(accessibility.width).toBe(390);
    expect(accessibility.controls.every(r=>r.left>=0&&r.right<=390&&r.height>0)).toBe(true);
    expect(accessibility.overflow).toBe(false);
    await use.tap();
    await page.waitForFunction(()=>/ursprünglicher Netzeckpunkt.*zweiten/i.test(document.querySelector("#measure-status")?.textContent??""));
    expect(await page.locator("#measure-status").getAttribute("role")).toBe("status");
    await page.locator("#measure-snap").tap();
    expect(await view.getAttribute("aria-keyshortcuts")).toBe("Enter Escape");
    await measure.tap();
    expect(await view.getAttribute("aria-keyshortcuts")).toBeNull();
    expect(await exactExport(page)).toEqual(bytes);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
