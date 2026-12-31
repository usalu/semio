/** 🌐 A bounded Chromium check exercises the guarded session with its actual browser Worker. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
const root=resolve(import.meta.dirname,"🗑️generated/held-label-browser"),fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"),{serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("browser worker holds, rechecks, applies and exports after an unrelated material edit",async()=>{
 const source=await Bun.file(fixture).text(),{origin,server}=await serveStaticSite(root),browser=await chromium.launch();
 try {
  const page=await browser.newPage();page.setDefaultTimeout(12000);await page.goto(origin);
  const result=await page.evaluate(async(source:string)=>{
   const {EditionSession}=await import("/edition.js"),session=new EditionSession("IFC2X3",new Blob([source])),control=()=>({signal:AbortSignal.timeout(8000)}),target={product:44n,relation:50n,set:49n,property:47n};
   try{
    await session.open(control());const handle=await session.holdPrivateLabelDraftV1(session.revision,target,control());
    await session.editPrivateMaterialAtRevision(session.revision,{kind:"setPrivateMaterial",product:44n,relation:51n,material:52n,value:"Changed concrete"},control());
    const checked=await session.recheckPrivateLabelDraftV1(handle,session.revision,control());
    await session.applyPrivateLabelDraftV1(handle,checked.revision,"REI60",control());
    return {text:await (await session.save(control())).text(),count:session.draftCommands().length};
   }finally{session.close()}
  },source);
  expect(result.count).toBe(2);expect(result.text).toBe(source.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Changed concrete');").replace("IFCLABEL('REI30')","IFCLABEL('REI60')"));
 }finally{await browser.close();await closeStaticSite(server)}
},30000);
