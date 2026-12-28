const path = require("node:path"), fs = require("node:fs"), assert = require("node:assert/strict");
const [toggle,driver,theme,cases] = ["🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎛️ToggleGroup/🟦️.tsx", "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🚗️UiDriver/🟦️.tsx", "🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css", "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎛️ToggleGroup/🧪️tests/wrapped.json"];
async function run(){
 const compiler=await require("@tailwindcss/node").compile(fs.readFileSync(theme,"utf8"),{base:path.dirname(path.resolve(theme)),onDependency:()=>{}});
 const ports={"@semio-tech/ui-react": "export * from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔘️Button/🟦️.tsx\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🔨️modules/🏷️class-name-composition/🟦️.ts\";", "@semio-tech/framework": "export * from \"./🧰️framework/🔨️modules/🕹️interaction/👆️gesture/🟦️.ts\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🧩️records/🟦️.ts\";", "@semio-tech/ui-contract/component": "export * from \"./🧰️framework/🔨️modules/🖱️ui/🧬️contract/🌱️values/🔤️text-chunks/🟦️.ts\";"};
 ports["@semio-tech/ui-react"]+=" export {useLabel} from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🏷️Label/🟦️.tsx\";";
 const bundle=await require("esbuild").build({
   stdin:{resolveDir:process.cwd(),loader:"tsx",contents:`
    import {initUiLocaleSync} from "./🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🟦️.ts";
    initUiLocaleSync(document.documentElement.lang);
    import {createRoot} from "react-dom/client";

    import {createShellScope,registerShellActivityRoot,ShellScopeProvider} from "./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx";
    import {createMemoryStoragePort} from "./🧰️framework/🔨️modules/🖱️ui/🔨️modules/🗄️storage-port/🟦️.ts";
    import {Popover,PopoverTrigger,PopoverContent} from "./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗨️Popover/🟦️.tsx";
    import {Select,SelectTrigger,SelectItem,SelectContent} from "./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔽️Select/🟦️.tsx";
    import {registerEscapeSurfaceV1} from "./🧰️framework/🔨️modules/🖱️ui/🔨️modules/🪟️window-pane-exclusivity/🟦️.ts";
    import {useState} from "react";
    const keep=event=>event.preventDefault();
    function Layer({id,kind}){
      const [open,change]=useState(true);
      return kind==="select"?<Select id={id} open={open} onOpenChange={change}><SelectTrigger aria-label={id}/><SelectContent onInteractOutside={keep}><SelectItem value="one">One</SelectItem></SelectContent></Select>
        :<Popover open={open} onOpenChange={change}><PopoverTrigger>{id}</PopoverTrigger><PopoverContent onInteractOutside={keep}><button type="button">{id}</button></PopoverContent></Popover>
    }
    registerEscapeSurfaceV1(1,e=>{e.target.closest("main").dataset.panel="closed";return true});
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
   for(const kind of ["popover","select"]){
     const page=await browser.newPage();
     page.setDefaultTimeout(4000);
     page.on("pageerror",err=>console.error(err.message.slice(0,200)));
     const host=id=>`<main id="${id}" data-kind="${kind}" tabindex="0"><section></section><aside></aside></main>`;
     await page.setContent('<!doctype html><html lang="en"><body>'+host("left")+host("right")+'</body></html>');
     await page.addScriptTag({type:"module",content:bundle.outputFiles[0].text});
     const layer=id=>page.locator("#"+id+" aside [data-"+kind+"-boundary]");
     for(const id of ["left","right"])await layer(id).first().waitFor({state:"attached"});
     await page.locator("#left").press("Escape");
     await layer("left").first().waitFor({state:"detached"});
     assert(await layer("right").count()>0);
     assert.equal(await page.locator("[data-panel]").count(),0);
     await page.locator("#left").press("Escape");
     assert.equal(await page.locator("#left").getAttribute("data-panel"),"closed");
     assert(await layer("right").count()>0);
     await page.locator("#right").press("Escape");
     await layer("right").first().waitFor({state:"detached"});
     assert.equal(await page.locator("#right").getAttribute("data-panel"),null);
     console.log(kind,"sibling popup, panel fallback and reverse direction passed");
     await page.close();
   }
 } finally {await browser.close()}
}
run().catch(error=>{console.error(error);process.exitCode=1;});
