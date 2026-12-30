import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,type Browser} from "playwright";
import {text} from "./ifc-logical-fixture.ts";
const directory=process.env.IFC_POC_TEST_DIR;if(!directory)throw Error("missing build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
test("private unset and explicit retype retain source and reopen untyped",async()=>{
 const {origin,server}=await serveStaticSite(resolve(directory));let browser:Browser|undefined;
 try{browser=await chromium.launch();let page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(10000);await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});
 const body=text.replace("DATA;","DATA;\n/* Bäume 🚧 ; #17 */").replaceAll("\n","\r\n"),bom=Buffer.from([239,187,191]);
 const original=Buffer.concat([bom,Buffer.from(body)]),unset=Buffer.concat([bom,Buffer.from(body.replace("IFCLOGICAL(.U.)","$"))]),retyped=Buffer.concat([bom,Buffer.from(body.replace("IFCLOGICAL(.U.)","IFCLABEL('New')"))]);
 const open=async(buffer:Buffer)=>{await page.locator("#file").setInputFiles({name:"retained.ifc",mimeType:"application/octet-stream",buffer});await page.getByText("Ready · 0 diagnostics",{exact:true}).waitFor();await page.locator("#entity").selectOption("16");await page.locator("#inspect-properties").click();await page.locator("#property-selector").selectOption("17")};
 const download=async()=>{const [item]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return readFile(await item.path())};
 await open(original);await page.locator("#property-unset").click();await page.locator("#property-set-type").waitFor({state:"visible"});expect(await page.locator("#property-set-type").inputValue()).toBe("");const browserUnset=await download();expect(browserUnset.equals(unset)).toBe(true);await Bun.write(resolve(import.meta.dirname,"🗑️generated/unset-browser.ifc"),browserUnset);
 await page.locator("#property-set-type").selectOption("IFCLABEL");expect(await page.locator("#undo").isDisabled()).toBe(true);await page.locator("#property-set-type").selectOption("");expect(await page.locator("#undo").isEnabled()).toBe(true);await page.locator("#property-set-type").selectOption("IFCLABEL");await page.locator("#property-value").fill("New");await page.locator("#property-apply").click();await page.locator("#property-unset").waitFor({state:"visible"});const browserRetyped=await download();expect(browserRetyped.equals(retyped)).toBe(true);await Bun.write(resolve(import.meta.dirname,"🗑️generated/retyped-browser.ifc"),browserRetyped);
 await page.locator("#undo").click();await page.locator("#property-set-type").waitFor({state:"visible"});expect(await page.locator("#property-set-type").inputValue()).toBe("");expect((await download()).equals(unset)).toBe(true);
 await page.locator("#undo").click();await page.locator("#property-unset").waitFor({state:"visible"});expect((await download()).equals(original)).toBe(true);
 await page.locator("#redo").click();await page.locator("#property-set-type").waitFor({state:"visible"});await page.locator("#redo").click();await page.locator("#property-unset").waitFor({state:"visible"});expect((await download()).equals(retyped)).toBe(true);
 await page.close();page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(10000);await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});await open(unset);expect(await page.locator("#property-set-type").inputValue()).toBe("");expect(await page.locator("#property-apply").isDisabled()).toBe(true);
 }finally{await browser?.close();await closeStaticSite(server)}
},60000);

test("unset visibility and private ownership guards in English and German",async()=>{
 const {origin,server}=await serveStaticSite(resolve(directory));let browser:Browser|undefined;
 try{browser=await chromium.launch();for(const lang of ["en","de"]){for(const variant of ["private","shared","unit"]){
 const page=await browser.newPage();
 const pageErrors:string[]=[];
 page.on("pageerror",error=>{if(pageErrors.length<3)pageErrors.push(error.message.slice(0,200));});
 try{
 page.setDefaultTimeout(10000);await page.goto(origin);await page.locator("#language").selectOption(lang);await page.locator("#editor").waitFor({state:"visible"});
 let body=text.replace("IFCLOGICAL(.U.)","$");
 if(variant==="shared")body=body.replace("(#16),#18);","(#16,#1),#18);");
 if(variant==="unit")body=body.replace("'Decision',$,$,$);","'Decision',$,$,#1);");
 await page.locator("#file").setInputFiles({name:"case.ifc",mimeType:"application/octet-stream",buffer:Buffer.from(body)});
 await page.locator("#entity").selectOption("16");await page.locator("#inspect-properties").click();await page.locator("#property-selector").selectOption("17");
 expect(await page.locator("#property-set-type").isVisible()).toBe(true);
 expect(await page.locator("#property-set-type").isDisabled()).toBe(variant!=="private");
 expect(await page.locator("#property-apply").isDisabled()).toBe(true);
 const status=await page.locator("#property-status").textContent();expect(status?.trim().length).toBeGreaterThan(0);
 if(variant==="unit")expect(status).toContain(lang==="de"?"Einheit":"unit");
 }catch(error){
  const readState=page.evaluate(()=>{
   const inspect=document.querySelector<HTMLButtonElement>("#inspect-properties");
   const select=document.querySelector<HTMLSelectElement>("#property-selector");
   return {
    selection:document.querySelector<HTMLSelectElement>("#entity")?.value,
    status:document.querySelector("#status")?.textContent?.trim().slice(0,300),
    propertyStatus:document.querySelector("#property-status")?.textContent?.trim().slice(0,300),
    inspectDisabled:inspect?.disabled,
    selectDisabled:select?.disabled,
    optionCount:select?.options.length,
   };
  }).catch(()=>null);
  const state=await Promise.race([readState,Bun.sleep(1000).then(()=>null)]);
  throw new Error("Unset property inspection failed "+JSON.stringify({lang,variant,state,pageErrors}),{cause:error});
 }finally{await page.close();}
 }}}
 finally{await browser?.close();await closeStaticSite(server)}
},60000);

test("type choice is a fenced draft and integer paste gets integer feedback",async()=>{
 const {origin,server}=await serveStaticSite(resolve(directory));let browser:Browser|undefined;
 try{browser=await chromium.launch();const page=await browser.newPage();page.setDefaultTimeout(10000);await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});
 const body=text.replace("IFCLOGICAL(.U.)","$").replace("(#17));","(#17,#22));").replace("ENDSEC;\nEND-ISO-10303-21;","#22=IFCPROPERTYSINGLEVALUE('Other',$,IFCLABEL('x'),$);\nENDSEC;\nEND-ISO-10303-21;");
 await page.locator("#file").setInputFiles({name:"draft.ifc",mimeType:"application/octet-stream",buffer:Buffer.from(body)});await page.locator("#entity").selectOption("16");await page.locator("#inspect-properties").click();await page.locator("#property-selector").selectOption("17");await page.locator("#property-set-type").selectOption("IFCINTEGER");
 await page.locator("#property-number").evaluate((el:HTMLInputElement)=>{const data=new DataTransfer();data.setData("text/plain","1\n2");el.dispatchEvent(new ClipboardEvent("paste",{clipboardData:data,bubbles:true,cancelable:true}))});expect(await page.locator("#status").textContent()).toContain("whole number");
 await page.locator("#property-selector").selectOption("22");await page.locator("#diagnostic-navigation-confirm").waitFor({state:"visible"});await page.locator("#diagnostic-navigation-keep").click();expect(await page.locator("#property-selector").inputValue()).toBe("17");expect(await page.locator("#property-set-type").inputValue()).toBe("IFCINTEGER");
 await page.locator("#property-selector").selectOption("22");await page.locator("#diagnostic-navigation-discard").click();expect(await page.locator("#property-selector").inputValue()).toBe("22");await page.locator("#property-selector").selectOption("17");expect(await page.locator("#property-set-type").inputValue()).toBe("");
 }finally{await browser?.close();await closeStaticSite(server)}
},60000);
