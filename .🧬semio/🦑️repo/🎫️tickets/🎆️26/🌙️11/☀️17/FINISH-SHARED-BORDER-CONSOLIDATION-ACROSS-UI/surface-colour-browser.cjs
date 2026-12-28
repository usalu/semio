const path = require("node:path"), fs = require("node:fs"), assert = require("node:assert/strict");
const [picker,theme,cases] = ["🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️ColourPicker/🟦️.tsx", "🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css", "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️ColourPicker/🎨️swatches/🧪️tests/palette.json"];
async function run(){
 const compiler=await require("@tailwindcss/node").compile(fs.readFileSync(theme,"utf8"),{base:path.dirname(path.resolve(theme)),onDependency:()=>{}});
 const bundle=await require("esbuild").build({
   stdin:{resolveDir:process.cwd(),loader:"tsx",contents:`
    import {initUiLocaleSync} from "./🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🟦️.ts";
    initUiLocaleSync(document.documentElement.lang);
    import {createRoot} from "react-dom/client";
    import {ColourPicker} from "./${picker}";
    createRoot(document.querySelector("main")).render(<ColourPicker id="ink" label="Ink" value="#0080ff" onPick={hex=>document.body.dataset.value=hex}/>);
   `},bundle:true,jsx:"automatic",write:false,define:{"process.env.NODE_ENV":'"production"'},logLevel:"silent",
 });
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 const data=JSON.parse(fs.readFileSync(cases,"utf8"));
 try {
 for(const hasTouch of [false,true])for(const {width,height,language} of data.layouts){
   const page=await browser.newPage({viewport:{width,height},hasTouch});
   page.setDefaultTimeout(2500);
   page.on("pageerror",err=>console.log(err.message.slice(0,200)));
   await page.setContent(`<!doctype html><html lang="${language}"><body><main></main></body></html>`);
   await page.addScriptTag({content:bundle.outputFiles[0].text});
   await page.waitForSelector("#ink");
   await page.waitForSelector("#ink [data-shared-border-overlay]", {state:"attached"});
   await page.click("#ink");
   await page.waitForSelector("[data-colour-palette]");
   const raw=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));
   await page.addStyleTag({content:compiler.build([...new Set(raw)])});
   await page.selectOption("select","cmyk");
   for(const summary of await page.locator("summary").all())await summary.click();
   await page.waitForTimeout(200);
   const report=await page.evaluate(()=>{
    const dialog=document.querySelector('[role=dialog]'), scroller=dialog.querySelector('[data-colour-scroll]'), palette=dialog.querySelector('[data-colour-palette]');
    const cells=[...palette.querySelectorAll("button")].map(element=>element.getBoundingClientRect());
    const gap=cells.some((r,i)=>i>0&&Math.abs(r.top===cells[i-1].top?r.left-cells[i-1].right:r.top-cells[i-1].bottom)>0.1);
    const trigger=document.querySelector("#ink");
    return {frame:!!trigger.querySelector("[data-shared-border-overlay]"),outer:dialog.scrollWidth-dialog.clientWidth,count:cells.length,gap,overflow:scroller.scrollWidth-scroller.clientWidth,axis:getComputedStyle(scroller).overflowX,scroll:scroller.scrollHeight>scroller.clientHeight,folds:dialog.querySelectorAll("details[open]").length,min:Math.min(...cells.flatMap(r=>[r.width,r.height])),outside:dialog.getBoundingClientRect().bottom-innerHeight,untranslated:dialog.innerText.includes("ui.host.")};
   });
   console.log(width,hasTouch,JSON.stringify(report));
   assert.ok(report.frame&&report.outer===0&&report.count===data.paletteSize&&!report.gap&&report.axis==="hidden"&&report.overflow===0&&report.scroll&&report.folds===data.folds&&report.min>=(hasTouch?44:24)&&report.outside<=1&&!report.untranslated);
   const end=page.locator("[data-colour-scroll] button").last();
   await end.focus();
   assert.ok(await end.evaluate(button=>{
      const row=button.getBoundingClientRect(),scroll=button.closest("[data-colour-scroll]").getBoundingClientRect();
      return button===document.activeElement&&row.top>=scroll.top-1&&row.bottom<=scroll.bottom+1;
   }));
   await page.locator("[data-colour-palette] button").first().click();
   assert.equal(await page.getAttribute("body","data-value"),"#000000");
   await page.close();
 }
 }finally{await browser.close()}
}
run().catch(e=>{console.error(e.message.slice(0,850));process.exitCode=1});
