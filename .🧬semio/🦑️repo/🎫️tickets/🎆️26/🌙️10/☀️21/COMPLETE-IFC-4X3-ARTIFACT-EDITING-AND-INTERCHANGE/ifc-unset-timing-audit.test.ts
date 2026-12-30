/** 🧭 Record the real unset-property interaction when loading overlaps selection. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {text} from "./ifc-logical-fixture.ts";
const directory=resolve(process.env.IFC_POC_TEST_DIR!),host=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("repeat direct open, selection and property inspection",async()=>{
 const {server,origin}=await host.serveStaticSite(directory),browser=await chromium.launch();
 try{for(let i=0;i<36;i++){const page=await browser.newPage();page.setDefaultTimeout(5000);const errors:string[]=[];page.on("pageerror",error=>errors.push(String(error)));try{
 await page.goto(origin);await page.locator("#language").selectOption(i%2?"de":"en");await page.locator("#editor").waitFor({state:"visible"});let body=text.replace("IFCLOGICAL(.U.)","$");if(i%3===1)body=body.replace("(#16),#18);","(#16,#1),#18);");if(i%3===2)body=body.replace("'Decision',$,$,$);","'Decision',$,$,#1);");
 await page.locator("#file").setInputFiles({name:"case.ifc",mimeType:"application/octet-stream",buffer:Buffer.from(body)});await page.locator("#entity").selectOption("16");await page.locator("#inspect-properties").click();
 try{await page.locator("#property-selector").selectOption("17",{timeout:3000})}catch(error){console.log(JSON.stringify({i,errors,state:await page.evaluate(()=>{const ids=["entity","inspect-properties","property-selector","property-status","status","diagnostic-navigation-confirm","operation"];return Object.fromEntries(ids.map(id=>{const e=document.getElementById(id) as HTMLInputElement|null;return[id,e?{value:e.value,disabled:e.disabled,hidden:e.hidden,text:e.textContent,open:(e as HTMLDialogElement).open}:null]}))})}));throw error}
 }finally{await page.close()}}
 expect(true).toBe(true);
 }finally{await browser.close();await host.closeStaticSite(server)}
},180000);
