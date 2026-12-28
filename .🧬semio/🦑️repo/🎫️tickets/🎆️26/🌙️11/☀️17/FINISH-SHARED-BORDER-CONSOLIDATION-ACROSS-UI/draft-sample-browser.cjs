const path = require("node:path"), fs = require("node:fs"), assert = require("node:assert/strict");
const [draft,samples,theme,cases] = ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/📄️draft-pages/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎁️sample-offer/🟦️.tsx", "🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/📄️draft-pages/🧪️tests/controls.json"];
async function run(){
 const compiler=await require("@tailwindcss/node").compile(fs.readFileSync(theme,"utf8"),{base:path.dirname(path.resolve(theme)),onDependency:()=>{}});
 const ports={"@semio-tech/ui-react": "export * from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔘️Button/🟦️.tsx\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🔨️modules/🏷️class-name-composition/🟦️.ts\";", "@semio-tech/framework": "export * from \"./🧰️framework/🔨️modules/🕹️interaction/👆️gesture/🟦️.ts\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🧩️records/🟦️.ts\";", "@semio-tech/ui-contract/component": "export * from \"./🧰️framework/🔨️modules/🖱️ui/🧬️contract/🌱️values/🔤️text-chunks/🟦️.ts\";"};
 const bundle=await require("esbuild").build({
   stdin:{resolveDir:process.cwd(),loader:"tsx",contents:`
    import {initUiLocaleSync} from "./🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🟦️.ts";
    initUiLocaleSync(document.documentElement.lang);
    import {createRoot} from "react-dom/client";

    import {PagedDraft,DRAFT_PAGE_UNITS} from "./${draft}";
    import {SampleOfferV1} from "./${samples}";
    const data=${fs.readFileSync(cases,"utf8")};
    const locale=document.documentElement.lang;
    const manifest={version:1,samples:Array.from({length:data.sampleCount},(_,i)=>({id:String(i),action:"open",title:{en:"Sample "+i,de:"Beispiel "+i},detail:{en:"Pictures of a bridge",de:"Aufnahmen einer Brücke"},files:[{path:"photo.jpg",bytes:3,type:"image/jpeg"}]}))};
    const hand=async()=>{};
    window.fetch=(_,options)=>new Promise((_,reject)=>options.signal.addEventListener("abort",()=>reject(options.signal.reason)));
    createRoot(document.querySelector("main")).render(<><div style={{display:"flex",height:"100vh",flexDirection:"column"}}><PagedDraft value={data.pages[0].padEnd(DRAFT_PAGE_UNITS,"x")+data.pages[1]} readOnly={true} label="Draft" pageLabel={locale==="de"?"Seite":"Page"} previousLabel="Previous" nextLabel="Next" /></div><SampleOfferV1 port={{manifest,url:path=>path}} locale={locale} hand={hand}/></>);
   `},plugins:[{name:"editor-ports",setup(build){
    build.onResolve({filter:/^@semio-tech\//},args=>ports[args.path]?{path:args.path,namespace:"ports"}:undefined);
    build.onLoad({filter:/.*/,namespace:"ports"},args=>({contents:ports[args.path],resolveDir:process.cwd()}));
 }}],bundle:true,format:"esm",external:["node:*","bun","bun:*"],jsx:"automatic",write:false,define:{"process.env.NODE_ENV":'"production"'},logLevel:"silent",
 });
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 const data=JSON.parse(fs.readFileSync(cases,"utf8"));
 try {
 for(const hasTouch of [false,true])for(const {width,height,language} of data.layouts){
   const page=await browser.newPage({viewport:{width,height},hasTouch});
   page.setDefaultTimeout(2500);
   page.on("pageerror",err=>console.log(err.message.slice(0,200)));
   await page.setContent(`<!doctype html><html lang="${language}"><head><meta name="viewport" content="width=device-width, initial-scale=1"></head><body><main></main></body></html>`);
   await page.addScriptTag({type:"module",content:bundle.outputFiles[0].text});

   const entries=page.locator("[data-semio-sample]");
   await entries.first().waitFor();
   const raw=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));
   const css=compiler.build([...new Set([...raw,"w-full","min-w-0","flex-col","shrink-0","overflow-y-auto"])]);
   await page.addStyleTag({content:css});
   await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
   const layout=await page.evaluate(()=>{
     const samples=[...document.querySelectorAll("[data-semio-sample]")];
     const box=e=>e.getBoundingClientRect();
     const select=document.querySelector("select"), field=select.closest("label");
     const row=field.parentElement, controls=[...row.querySelectorAll(":scope > [data-shared-border-cell]")];
     const pane=document.querySelector("[data-semio-floating-pane=sample-offer]");
     const close=document.querySelector("[data-semio-sample-close]");
     return {draft:controls.length===3&&row.hasAttribute("data-shared-border-cells")&&controls.every((el,i)=>!i||Math.abs(box(controls[i-1]).right-box(el).left)<1),
       sample:samples.every((el,i)=>el.hasAttribute("data-shared-border-cell")&&(!i||Math.abs(box(samples[i-1]).bottom-box(el).top)<1)),
       contained:box(close).bottom<=box(pane).bottom+1&&box(pane).left>=-1&&box(pane).right<=innerWidth+1&&row.scrollWidth<=row.clientWidth+1,
       scroll:document.querySelector("textarea").scrollWidth>document.querySelector("textarea").clientWidth,
       count:samples.length};
   });
   console.log(width,height,hasTouch,layout);
   assert.deepEqual(layout,{draft:true,sample:true,contained:true,scroll:true,count:data.sampleCount});
   await entries.last().click();
   const cancel=page.locator("[data-semio-sample-cancel]");
   await cancel.waitFor();
   const visible=await page.evaluate(()=>{
     const pane=document.querySelector("[data-semio-floating-pane=sample-offer]").getBoundingClientRect();
     return ["progress","[data-semio-sample-cancel]"].every(selector=>{
       const b=document.querySelector(selector).getBoundingClientRect();
       return b.top>=pane.top-1 && b.bottom<=pane.bottom+1 && b.width>0 && b.height>0;
     });
   });
   assert.ok(visible,"progress and cancel remain visible together");
   await cancel.click();
   await entries.first().waitFor();
   await page.locator("[data-semio-sample-close]").click();
   await page.getByRole("button",{name:"Next"}).click();
   assert.equal(await page.locator("textarea").inputValue(),data.pages[1]);
   await page.locator("select").selectOption("0");
   assert.ok((await page.locator("textarea").inputValue()).startsWith(data.pages[0]));
   await page.close();
 }
 }finally{await browser.close()}
}
run().catch(e=>{console.error(e.stack.slice(0,1150));process.exitCode=1});
