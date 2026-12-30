const path = require("node:path"), fs = require("node:fs"), assert = require("node:assert/strict");
const theme = "🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css";
async function run(){
 const compiler=await require("@tailwindcss/node").compile(fs.readFileSync(theme,"utf8"),{base:path.dirname(path.resolve(theme)),onDependency:()=>{}});
 const ports={"@semio-tech/ui-react": "export * from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔘️Button/🟦️.tsx\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🔨️modules/🏷️class-name-composition/🟦️.ts\";", "@semio-tech/framework": "export * from \"./🧰️framework/🔨️modules/🕹️interaction/👆️gesture/🟦️.ts\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🧩️records/🟦️.ts\";", "@semio-tech/ui-contract/component": "export * from \"./🧰️framework/🔨️modules/🖱️ui/🧬️contract/🌱️values/🔤️text-chunks/🟦️.ts\";"};
 ports["@semio-tech/ui-react"]+=" export {useLabel} from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🏷️Label/🟦️.tsx\";";
 const bundle=await require("esbuild").build({
   stdin:{resolveDir:process.cwd(),loader:"tsx",contents:`
    import {initUiLocaleSync} from "./🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🟦️.ts";
    initUiLocaleSync(document.documentElement.lang);
    import {createRoot} from "react-dom/client";

    import {Search,ownsEditorKeyTarget,queryWindowSearchInput} from "./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🟦️.tsx";
    window.claimed=[];
    window.submitted=[];
    function Pane({name}){
      return <section data-shell-id={name}><div data-slot="window" data-active="true">
        <div data-editor-key-owner="" id={name}><div data-slot="window" data-active="true"><div data-engagement-viewport="" tabIndex={0}/></div><canvas data-engagement-viewport="" tabIndex={0}/><input type="range"/></div>
        <button id={name+"-before"}>Before</button>
        <Search active input={{id:"search-input",onAbort:()=>{},onSubmit:value=>window.submitted.push(value)}} possibles={[{id:"sphere",label:"Sphere",onSelect:()=>window.submitted.push("sphere")}]} />
        <button>After</button>
      </div></section>;
    }
    createRoot(document.querySelector("main")).render(<><Pane name="left"/><Pane name="right"/></>);
    window.addEventListener("keydown",event=>{
      if(event.key!=="x")return;
      for(const root of document.querySelectorAll("[data-editor-key-owner]")){
        if(ownsEditorKeyTarget(root,event.target))window.claimed.push([root.id,queryWindowSearchInput(true,root)?.closest("[data-shell-id]")?.dataset.shellId]);
      }
    },true);
   `},plugins:[{name:"editor-ports",setup(build){
    build.onResolve({filter:/^@semio-tech\//},args=>ports[args.path]?{path:args.path,namespace:"ports"}:undefined);
    build.onLoad({filter:/.*/,namespace:"ports"},args=>({contents:ports[args.path],resolveDir:process.cwd()}));
 }}],bundle:true,format:"esm",external:["node:*","bun","bun:*"],jsx:"automatic",write:false,define:{"process.env.NODE_ENV":'"production"'},logLevel:"silent",
 });
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 try {
  const page=await browser.newPage({viewport:{width:720,height:550}});
  page.on("pageerror",error=>console.error(error.message));
  await page.setContent('<!doctype html><html lang="en"><body><main></main></body></html>');
  await page.addScriptTag({type:"module",content:bundle.outputFiles[0].text});
  await page.locator("canvas").first().waitFor({timeout:4000});
  const classes=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));
  await page.addStyleTag({content:compiler.build([...new Set(classes)])});
  for(const name of ["left","right"]){
    const pane=page.locator('[data-shell-id="'+name+'"]');
    await pane.locator("canvas").press("x");
    await pane.locator('input[type="range"]').press("x");
    const line=pane.locator('[data-slot="search"] input').first();
    await line.press("Escape");
    assert.equal(await pane.locator("canvas").evaluate(el=>document.activeElement===el),true);
    await line.fill("sp",{timeout:3000});
    await line.press("Shift+Tab");
    assert.equal(await page.evaluate(()=>document.activeElement.id),name+"-before");
    await line.press("Tab");
    assert.equal((await line.inputValue()).toLowerCase(),"sphere");
    await line.press("Tab");
    assert.equal(await line.evaluate(e=>document.activeElement===e),false);
  }
  assert.deepEqual(await page.evaluate(()=>window.claimed),[["left","left"],["right","right"]]);
  assert.deepEqual(await page.evaluate(()=>window.submitted),[]);
  console.log("Both editor windows preserved focus traversal, completion and viewport key ownership");
 } finally {await browser.close()}
}
run().catch(error=>{console.error(error);process.exitCode=1;});
