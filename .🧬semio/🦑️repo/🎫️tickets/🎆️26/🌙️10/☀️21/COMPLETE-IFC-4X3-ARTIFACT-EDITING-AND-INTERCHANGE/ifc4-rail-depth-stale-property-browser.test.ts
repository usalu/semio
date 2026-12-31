/** 🧾 Keeps an independent property draft legible after a native wall depth revision. */
import {expect, test} from "bun:test";
import {chromium} from "playwright";
import {candidate,closeStaticSite,exactExport,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import {buildRailInchFixture} from "./ifc4-rail-inch-fixture.ts";

const extra=[
  "#1310=IFCPROPERTYSINGLEVALUE('Reference',$,IFCLABEL('Existing'),$);",
  "#1311=IFCPROPERTYSET('0VR9VgJ8P5X9qES$MRi_N4',$,'Pset_WallCommon',$,(#1310));",
  "#1312=IFCRELDEFINESBYPROPERTIES('0VR9VgJ8P5X9qES$MRi_N5',$,$,$,(#219),#1311);",
];
const withProperty=(source:string)=>source.replace("\nENDSEC;\nEND-ISO-10303-21;", "\n"+extra.join("\n")+"\nENDSEC;\nEND-ISO-10303-21;");

test("geometry marks retained property rows stale and keeps the separate draft visible",async()=>{
  const {before,after}=await buildRailInchFixture();
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(7500);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles({name:"wall-with-property.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(withProperty(before))});
    await selectProduct(page,219);
    await page.getByRole("button",{name:"Inspect properties"}).click();
    const selector=page.locator("#property-selector"),field=page.locator("#property-value");
    await selector.selectOption("o:1312:1311:1310");
    await page.getByRole("button",{name:"Check editing"}).click();
    await page.locator("#property-value:not([readonly])").waitFor();
    await field.fill("Unsubmitted label");
    await page.getByRole("button",{name:"Read depth"}).click();
    await page.waitForFunction(()=>document.querySelector("#ifc-column-depth-inspection")?.textContent==="Extrusion depth: 120. in");
    await page.getByLabel("Extrusion depth (in)").fill("144");
    await page.getByRole("button",{name:"Apply depth"}).click();
    await page.locator("#undo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(withProperty(after));
    expect(await field.inputValue()).toBe("Unsubmitted label");
    expect(await field.evaluate(node=>(node as HTMLTextAreaElement).readOnly)).toBe(true);
    expect(await selector.isDisabled()).toBe(true);
    expect(await page.locator("#property-apply").isDisabled()).toBe(true);
    expect(await page.locator("#property-status").textContent()).toBe("Model changed. Your draft is retained. Inspect properties to refresh.");
    await page.getByRole("button",{name:"Inspect properties"}).click();
    const dialog=page.locator("#diagnostic-navigation-confirm[open]");
    await dialog.waitFor();
    await dialog.locator("#diagnostic-navigation-discard").click();
    await selector.selectOption("o:1312:1311:1310");
    expect(await field.inputValue()).toBe("Existing");
    expect(await page.locator("#property-status").textContent()).toBe("Read-only");
  }finally{await browser.close();await closeStaticSite(server);}
},90000);
