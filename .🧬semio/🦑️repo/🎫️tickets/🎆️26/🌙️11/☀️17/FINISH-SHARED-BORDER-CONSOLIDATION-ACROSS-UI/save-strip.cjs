const path=require("node:path"),fs=require("node:fs"),assert=require("node:assert/strict");
const read=file=>fs.readFileSync(file,"utf8");
const source="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/💾️save-state/🟦️.tsx",theme="🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css",cases=JSON.parse(read("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/🧪️tests/🧫️fixtures/recovery.json"));
async function run(){
 const compiler=await require("@tailwindcss/node").compile(read(theme),{base:path.dirname(path.resolve(theme)),onDependency(){}});
 const contents=`
 import {createRoot} from "react-dom/client";
 import * as React from "react";
 import {SharedBorderRow} from "./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx";
 import schema from "./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧬️schema/🔣️.json";
 const documentLibraryTextV1=(locale,key)=>schema.definitions.Words.const[key][locale];
 ${read(source).slice(read(source).indexOf("export type BrowserSaveStatePropsV1"))}
 window.events=[];
 createRoot(document.querySelector("main")).render(<BrowserSaveStateV1 locale={document.documentElement.lang} handover="lost" onSaveFile={()=>window.events.push("save")} onOpenCopy={()=>window.events.push("copy")}/>);
 `;
 const bundle=await require("esbuild").build({stdin:{resolveDir:process.cwd(),loader:"tsx",contents},bundle:true,jsx:"automatic",write:false,define:{"process.env.NODE_ENV":'"production"'},logLevel:"silent"});
 const browser=await require("playwright").chromium.launch({channel:"chromium",args:["--disable-gpu"]});
 try {
 for(const {locale,widths,save} of cases){
  const page=await browser.newPage();
  await page.setContent(`<!doctype html><html lang="${locale}"><body class="semio-scope"><main style="width:144px;height:24px;display:flex"></main></body></html>`);
  await page.addScriptTag({content:bundle.outputFiles[0].text});
  await page.waitForSelector("button");
  const classes=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));
  await page.addStyleTag({content:compiler.build([...new Set(classes)])});
  const row=page.locator('[role=status]');
  for(const width of widths){
   await page.locator("main").evaluate((el,n)=>el.style.width=n+"px",width);
   await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));
   const metrics=await row.evaluate(el=>{
    const [label,a,b]=[...el.children].map(c=>c.getBoundingClientRect());
    return {width:el.clientWidth,scroll:el.scrollWidth,tab:el.tabIndex,gap:[a.left-label.right,b.left-a.right],height:el.clientHeight};
   });
   console.log(locale,width,metrics);
   assert.ok(metrics.width<=width&&metrics.height===24);
   assert.deepEqual(metrics.gap,[0,0]);
   assert.equal(metrics.tab,metrics.width<metrics.scroll?0:-1);
   const actions=row.locator("button");
   for(let i=0;i<2;i++){
    const button=actions.nth(i);
    if(!i)await button.focus();else await page.keyboard.press("Tab");
    assert.ok(await button.evaluate(el=>{const b=el.getBoundingClientRect(),p=el.parentElement.getBoundingClientRect();return el===document.activeElement&&b.left>=p.left-1&&b.right<=p.right+1}));
    await button.click({timeout:1500});
   }
   assert.deepEqual(await page.evaluate(()=>window.events.splice(0)),save);
  }
  await page.close();
 }
 }finally{await browser.close()}
}
run().catch(e=>{console.error(e.message.slice(0,600));process.exitCode=1});
