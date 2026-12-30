import {chromium} from "playwright";
import {candidate,closeStaticSite,openFixture,rows,selectProduct,serveStaticSite,inventory} from "./ifc-selected-body-browser-helpers.ts";
const {server,origin}=await serveStaticSite(candidate),browser=await chromium.launch();
try {
 console.log("pin",(await inventory()).sha256);
 for(const [index,row] of rows.entries()){
  const language=index?"de":"en",page=await browser.newPage({viewport:{width:320,height:900}});page.setDefaultTimeout(30000);
  await openFixture(page,origin,row.file,language);await selectProduct(page,row.id);
  const button=page.locator("#selected-preview");
  console.log(language,"initial",await button.ariaSnapshot());
  await button.focus(); console.log(language,"focused before",await page.evaluate(()=>document.activeElement?.id));
  await page.keyboard.press("Enter");
  if(process.env.IFC_EXPECT_NO_STEAL)await page.locator("#wireframe").focus();
  await page.waitForFunction((expected)=>document.querySelector('#selected-preview + [role="status"]')?.textContent===expected,language==="de"?"Körper geladen.":"Body loaded.",{timeout:60000});
  if(process.env.IFC_EXPECT_NO_STEAL && await page.evaluate(()=>document.activeElement?.id)!=="wireframe")throw Error(language+" initial load stole focus"); if(process.env.IFC_EXPECT_FOCUS && await page.evaluate(()=>document.activeElement?.id)!=="focus-selection")throw Error(language+" initial load did not move focus to fit selection"); console.log(language,"loaded",await button.ariaSnapshot(),"focus",await page.evaluate(()=>({tag:document.activeElement?.tagName,id:document.activeElement?.id,button:(document.querySelector("#selected-preview") as HTMLElement)?.outerHTML,status:document.querySelector('#selected-preview + [role="status"]')?.outerHTML}))); await page.keyboard.press("Tab"); console.log(language,"next tab",await page.evaluate(()=>({tag:document.activeElement?.tagName,id:document.activeElement?.id})));
  await page.locator("#name").fill("Accessibility revision");await page.locator("#apply").click();await page.waitForFunction(()=>!(document.querySelector("#undo") as HTMLButtonElement).disabled);
  console.log(language,"edited",await button.ariaSnapshot(),"status",await page.locator('#selected-preview + [role="status"]').textContent());
  await button.focus();await page.keyboard.press("Enter");await page.waitForFunction((expected)=>document.querySelector('#selected-preview + [role="status"]')?.textContent===expected,language==="de"?"Körper geladen.":"Body loaded.",{timeout:60000});
  if(process.env.IFC_EXPECT_FOCUS && await page.evaluate(()=>document.activeElement?.id)!=="focus-selection")throw Error(language+" reload did not move focus to fit selection"); console.log(language,"reload focus",await page.evaluate(()=>document.activeElement?.id));
  for(const id of ["selected-preview","focus-selection"]){const x=page.locator("#"+id),box=await x.boundingBox();console.log(language,id,"box",JSON.stringify(box),"snapshot",await x.ariaSnapshot());}
  await page.addScriptTag({path:require.resolve("axe-core")});const result=await page.evaluate(async()=>await (window as any).axe.run(document,{runOnly:{type:"tag",values:["wcag2a","wcag2aa","wcag21a","wcag21aa"]}}));console.log(language,"axe",JSON.stringify(result.violations.map((v:any)=>({id:v.id,impact:v.impact,nodes:v.nodes.map((n:any)=>({target:n.target,summary:n.failureSummary}))}))));
  await page.close();
 }
}finally{await browser.close();await closeStaticSite(server)}
