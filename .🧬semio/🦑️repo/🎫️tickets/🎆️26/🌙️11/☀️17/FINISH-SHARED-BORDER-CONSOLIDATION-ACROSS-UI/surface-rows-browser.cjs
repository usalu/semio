const path = require("node:path"), fs = require("node:fs"), assert = require("node:assert/strict");
const [theme,cases,source] = ["🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎞️editor-feedback/surface-rows.json", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-documents/🟦️.tsx"];
async function run(){
 const compiler=await require("@tailwindcss/node").compile(fs.readFileSync(theme,"utf8"),{base:path.dirname(path.resolve(theme)),onDependency:()=>{}});
 const ports={"@semio-tech/ui-react": "export * from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔽️Select/🟦️.tsx\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🔨️modules/🏷️class-name-composition/🟦️.ts\";"};
 ports["@semio-tech/ui-react"] += ' export * from "./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌈️Surface/🟦️.tsx"; export function useShellScope(){}';
 ports["../🎚️shell-model/🟦️.tsx"]='export const TRANSIENT_NOTICE_TONE_CLASS={info:"bg-popover"}; export function scheduleShellTransientNoticeDismissV1(){}';
 ports["../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts"]='export function sharedBrowserFolderV1(){}';
 ports["../🗂️local-catalog/🟦️.ts"]='export function localCatalogBindingV1(){}';
 ports["./🕰️changed-at/🟦️.ts"]='export function folderDocumentChangedAtV1(){} export function hostFolderTimestampRouteV1(){}';
 ports["@semio-tech/ui-react"] += ' export * from "./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🚧️WindowContentDeadLine/🟦️.tsx";';
 ports["@semio-tech/framework"]='export function canvas2dLayerRecords(){}';
 const bundle=await require("esbuild").build({
   stdin:{resolveDir:path.dirname(path.resolve(source)),loader:"tsx",contents:`
    import {createRoot} from "react-dom/client";
    import {LocalDocumentsDialogV1} from "./🟦️.tsx";
    import {SelectionOutlineV1} from "../../📐️Canvas2dHost/🌳️outline/🟦️.tsx";
    import {OpeningProgress} from "../../🌐️World3dHost/🖼️last-picture/opening-progress.tsx";
    import {TransientNotice} from "../🍞️transient-notice/🟦️.tsx";
    const documents=Array.from({length:60},(_,i)=>({documentId:String(i),name:"Document "+i+"x".repeat(80),admittedAtMs:i+1,schema:"s",storage:"folder",target:"/d/"+i,surface:{pluginId:"p",appId:"p.editor"}}));
    const noop=()=>{};
    function Panel() {
      const locale=document.documentElement.lang;
      if(window.data.outlineOnly){
        const rows=documents.map((doc,index)=>({id:doc.documentId,label:doc.name,selected:index===0}));
        const [earlier,later]=window.data.outline.pages;
        const outline={rows,label:"Layers",hint:"Hints ".repeat(120),summary:"Layers",offset:0,total:101,after:"d",before:null,domainId:"strokes",granularity:"stroke",page:{action:"page",step:50,earlier,later}};
        return <SelectionOutlineV1 outline={outline} onAction={noop} onLeave={noop}/>;
      }
      if(window.data.openingOnly)return <OpeningProgress locale={locale} percent={23} seconds={54} rebuilding notice>
        <div data-shared-border-cell="">{"Long".repeat(window.data.opening.longWord)}</div>
      </OpeningProgress>;
      return window.data.noticeOnly ? <TransientNotice notice={{id:1,kind:"info",held:true,message:"Overflow".repeat(300),details:{label:"Details",items:["a","b"]}}} onClose={noop} closeLabel="Close"/> :
        <LocalDocumentsDialogV1 documents={documents} currentId="1" locale={locale} renaming={null} changedAt={async()=>null} onOpen={noop} onClose={noop} onRename={noop}/>;
    }
    createRoot(document.querySelector("main")).render(<Panel/>);
   `},plugins:[{name:"editor-ports",setup(build){
    build.onResolve({filter:/.*/},args=>ports[args.path]?{path:args.path,namespace:"ports"}:undefined);
    build.onLoad({filter:/.*/,namespace:"ports"},args=>({contents:ports[args.path],resolveDir:process.cwd()}));
 }}],bundle:true,format:"esm",external:["node:*","bun","bun:*"],jsx:"automatic",write:false,define:{"process.env.NODE_ENV":'"production"'},logLevel:"silent",
 });
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 const data=JSON.parse(fs.readFileSync(cases,"utf8"));
 try {
 for(const {width,height,locale,touch} of data.layouts){
   const page=await browser.newPage({viewport:{width,height},hasTouch:touch});
   page.setDefaultTimeout(3000);
   page.on("console",message=>console.log(message.text().slice(0,240)));
   page.on("pageerror",error=>console.error(error.message));
   for(const [noticeOnly,openingOnly,outlineOnly] of [[false,false],[true,false],[false,true],[false,false,true]]){
   data.outlineOnly=outlineOnly;
   data.openingOnly=openingOnly;
   data.noticeOnly=noticeOnly;
   const mount=async css=>{
     await page.goto("about:blank");
     await page.setContent(`<!doctype html><html lang="${locale}"><head><meta name="viewport" content="width=device-width, initial-scale=1"><style>${css}</style></head><body class="semio-scope" style="--navbar-band-height:32px;--window-chrome-scroll-clearance:32px"><main></main></body></html>`);
     await page.evaluate(data=>window.data=data,data);
     await page.addScriptTag({type:"module",content:bundle.outputFiles[0].text});
     await page.waitForSelector(openingOnly?"progress":"button");
   };
   const classes=()=>page.evaluate(()=>Array.from(document.querySelectorAll("[class]")).flatMap(el=>[...el.classList]));
   await mount("");
   const utilityClasses=await classes();
   if(outlineOnly){
     await page.getByRole("button",{name:"Layers"}).click();
     utilityClasses.push(...await classes());
   }
   await mount(compiler.build([...new Set(utilityClasses)]));
   if(outlineOnly){
     await page.getByRole("button",{name:"Layers"}).click();
     const list=page.getByRole("listbox");
     await list.press("End");
     const measured=await list.evaluate(el=>{
       const [a,b]=el.parentElement.querySelectorAll("button");
       const bounds=el.parentElement.getBoundingClientRect();
       return {top:bounds.top,x:bounds.x,right:bounds.right,overflow:el.scrollWidth-el.clientWidth,height:el.clientHeight,total:el.scrollHeight,end:bounds.bottom,scroll:el.scrollTop,gap:b.getBoundingClientRect().left-a.getBoundingClientRect().right};
     });
     console.log("outline",width,measured);
     assert(measured.top===32&&measured.x===0&&measured.right<=width&&measured.overflow===0);
     assert(measured.scroll>0&&measured.height>=Math.min(96,height*.25)&&measured.end<=height&&measured.gap===0);
     continue;
   }
   const scroll=page.locator("[data-shared-border-scroll]").first();
   await page.evaluate(()=>document.fonts.ready);
   if(openingOnly){
     await page.waitForFunction(()=>document.querySelector("[data-shared-border-scroll]").tabIndex===0);
     await scroll.focus();
     await page.keyboard.press("End");
     await page.waitForFunction(()=>document.querySelector("[data-shared-border-scroll]").scrollTop>0);
     const opening=await scroll.evaluate(el=>({width:el.scrollWidth-el.clientWidth,height:el.clientHeight,outer:scrollY,top:el.getBoundingClientRect().top}));
     console.log("opening",width,opening);
     assert(opening.width<=1 && opening.height<=height*.6+1 && opening.top===0 && opening.outer===0);
     continue;
   }
   const result=await scroll.evaluate(el=>{
     const root=el.closest("[role=dialog],[data-semio-transient-notice]");
     const box=el.getBoundingClientRect();
     const footer=[...root.querySelectorAll("button")].at(-1).getBoundingClientRect();
     const first=el.querySelector("li");
     const gap=first?.querySelector("[data-document-open]")?.getBoundingClientRect().right-first?.querySelector("button+button")?.getBoundingClientRect().left;
     return {height:el.clientHeight,total:el.scrollHeight,x:el.scrollWidth-el.clientWidth,bottom:box.bottom,footer:footer.top,end:footer.bottom,top:root.getBoundingClientRect().top,gap};
   });
   console.log(width,noticeOnly,JSON.stringify(result));
   assert(result.height>0&&result.height<result.total&&result.x<=1);
   assert(result.end<=height&&Math.abs(result.footer-result.bottom)<=2);
   if(!noticeOnly)assert.equal(result.gap,0);
   else assert.equal(result.top,32);
   if(noticeOnly)await page.locator("summary").click();
   await scroll.evaluate(el=>el.scrollTop=el.scrollHeight);
   const after=await scroll.evaluate(el=>{
     const root=el.closest("[role=dialog],[data-semio-transient-notice]");
     return [el.scrollTop,window.scrollY,[...root.querySelectorAll("button")].at(-1).getBoundingClientRect().bottom];
   });
   assert(after[0]>0 && after[1]===0 && after[2]===result.end);
   if(!noticeOnly){
     await page.locator("li:last-of-type button").last().click();
     await page.keyboard.press("Escape");
     assert.equal(await page.evaluate(()=>document.activeElement.dataset.documentOpen),"0");
   }
   }
   await page.close();
 }
 }finally{await browser.close()}
}
run().catch(e=>{console.error(e.message.slice(0,1150));process.exitCode=1});
