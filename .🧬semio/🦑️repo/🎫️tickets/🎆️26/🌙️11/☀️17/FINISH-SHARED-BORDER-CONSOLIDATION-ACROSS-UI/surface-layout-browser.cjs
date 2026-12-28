const path = require("node:path"), fs = require("node:fs"), assert = require("node:assert/strict");
const theme="🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css";
async function run(){
 const compiler=await require("@tailwindcss/node").compile(fs.readFileSync(theme,"utf8"),{base:path.dirname(path.resolve(theme)),onDependency:()=>{}});
 const ports={"@semio-tech/ui-react": "export * from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔘️Button/🟦️.tsx\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🔨️modules/🏷️class-name-composition/🟦️.ts\";", "@semio-tech/framework": "export * from \"./🧰️framework/🔨️modules/🕹️interaction/👆️gesture/🟦️.ts\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🧩️records/🟦️.ts\";", "@semio-tech/ui-contract/component": "export * from \"./🧰️framework/🔨️modules/🖱️ui/🧬️contract/🌱️values/🔤️text-chunks/🟦️.ts\";"};
 ports["@semio-tech/ui-react"]+=" export {useLabel} from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🏷️Label/🟦️.tsx\";";
 ports["@semio-tech/ui-react"]+=" export {registerEscapeKeeperV1,registerEscapeSurfaceV1} from \"./🧰️framework/🔨️modules/🖱️ui/🔨️modules/🪟️window-pane-exclusivity/🟦️.ts\";";
 const bundle=await require("esbuild").build({
   stdin:{resolveDir:process.cwd(),loader:"tsx",contents:`
    import {initUiLocaleSync} from "./🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🟦️.ts";
    initUiLocaleSync(document.documentElement.lang);
    import {createRoot} from "react-dom/client";

    import {createShellScope,registerShellActivityRoot,ShellScopeProvider} from "./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx";
    import {createMemoryStoragePort} from "./🧰️framework/🔨️modules/🖱️ui/🔨️modules/🗄️storage-port/🟦️.ts";
    import {SurfaceEmptyStateOverlayV1,SurfaceStartsContextV1} from "./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🈳️empty-state/🟦️.tsx";
    import {GraphEmptyHint} from "./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🫥️empty-hint/🟦️.tsx";
    import states from "./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🈳️empty-state/🧫️fixtures/🔣️.json";
    import {registerEscapeSurfaceV1} from "@semio-tech/ui-react";
    registerEscapeSurfaceV1(1,()=>{document.body.dataset.closed="yes";return true});
    const {examples,language}=window.scenario;
    const run=id=>document.body.dataset.loaded=id;
    function Layer({id}){
      return <SurfaceStartsContextV1.Provider value={{examples:examples.map((label,i)=>({label,id:String(i)})),loadExample:run}}>
      {id==="graph"?<GraphEmptyHint language={language} onSearch={()=>run("search")}/>:<SurfaceEmptyStateOverlayV1 state={states.valid[language==="en"?0:1]} run={run}/>}
      </SurfaceStartsContextV1.Provider>
    }
    for(const root of document.querySelectorAll("main")){
      const scope=createShellScope({shellId:root.id,initialLocale:document.documentElement.lang,storage:createMemoryStoragePort()});
      scope.rootRef.current=root;
      scope.portalLayerRef.current=root.querySelector("aside");
      registerShellActivityRoot(root);
      createRoot(root.querySelector("section")).render(<ShellScopeProvider scope={scope}><Layer id={root.id} kind={root.dataset.kind}/></ShellScopeProvider>);
    }
   `},plugins:[{name:"editor-ports",setup(build){
    build.onResolve({filter:/^@semio-tech\//},args=>ports[args.path]?{path:args.path,namespace:"ports"}:undefined);
    build.onLoad({filter:/.*/,namespace:"ports"},args=>({contents:ports[args.path],resolveDir:process.cwd()}));
 }}],bundle:true,format:"esm",external:["node:*","bun","bun:*"],jsx:"automatic",write:false,define:{"process.env.NODE_ENV":'"production"'},logLevel:"silent",
 });
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 try {
   for(const scenario of require(path.resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🈳️empty-state/🧫️fixtures/surface-layout.json"))){
     const {language,width,height,scroll}=scenario;
     for (const id of ["surface","graph"]){
       const page=await browser.newPage({viewport:{width:800,height:580}});
       page.setDefaultTimeout(3500);
       const errors=[];
       page.on("pageerror",err=>{errors.push(err.message);console.error(err.message.slice(0,200))});
       await page.setContent(`<!doctype html><html lang="${language}"><body><main id="${id}" style="position:relative;overflow:hidden;width:${width}px;height:${height}px"><section></section><aside></aside></main></body></html>`);
       await page.evaluate(input=>window.scenario=input,scenario);
       await page.addScriptTag({type:"module",content:bundle.outputFiles[0].text});
       const group=page.getByRole("group");
       await group.waitFor();
       const styles=async()=>page.addStyleTag({content:compiler.build(await page.evaluate(()=>[...new Set([...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]))]))});
       await styles();
       const toggle=group.locator("button").nth(1);
       await toggle.click();
       await styles();
       const measurements=await group.evaluate(group=>{
         const bounds=group.getBoundingClientRect();
         const viewport=group.closest("main").getBoundingClientRect();
         const rows=[...group.querySelectorAll("[data-shared-border-wrap]")];
         const first=rows[0]?.getBoundingClientRect(),last=rows[1]?.getBoundingClientRect();
         return {dimensions:[group.clientHeight,group.scrollHeight,bounds.height,group.firstElementChild.getBoundingClientRect().height,group.scrollTop],contained:bounds.top>=viewport.top&&bounds.left>=viewport.left&&bounds.bottom<=viewport.bottom+0.5&&bounds.right<=viewport.right+0.5,
           wide:group.scrollWidth>group.clientWidth||[...group.querySelectorAll("button")].some(b=>b.scrollWidth>b.clientWidth),scrolls:group.scrollHeight>group.clientHeight,
           seam:last&&first?last.top-first.bottom:null,minHeight:Math.min(...[...group.querySelectorAll("button")].map(b=>b.getBoundingClientRect().height))};
       });
       console.log(id,language,width,JSON.stringify(measurements));
       assert(measurements.contained&&!measurements.wide);
       assert.equal(measurements.scrolls,scroll);
       assert.equal(measurements.seam,0);
       assert(measurements.minHeight>=44);
       const end=group.getByRole("button",{name:scenario.examples[1]});
       await end.focus();
       await page.keyboard.press("Escape");
       assert.equal(await page.locator("body").getAttribute("data-closed"),null);
       assert(await toggle.evaluate(el=>el===document.activeElement));
       await page.keyboard.press("Enter");
       await end.click();
       assert.equal(await page.locator("body").getAttribute("data-loaded"),"1");
       await toggle.press("Escape");
       assert.equal(await page.locator("body").getAttribute("data-closed"),"yes");
       assert.deepEqual(errors,[]);
       await page.close();
     }
   }
 } finally {await browser.close()}
}
run().catch(error=>{console.error(error.errors?.map(x=>x.text).slice(0,10)??error);process.exitCode=1;});
