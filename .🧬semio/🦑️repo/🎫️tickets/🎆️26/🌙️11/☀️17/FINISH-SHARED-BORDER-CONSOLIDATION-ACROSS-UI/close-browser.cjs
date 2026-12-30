const path = require("node:path"), fs = require("node:fs"), assert = require("node:assert/strict");
const theme = "🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css";
async function run(){
 const compiler=await require("@tailwindcss/node").compile(fs.readFileSync(theme,"utf8"),{base:path.dirname(path.resolve(theme)),onDependency:()=>{}});
 const ports={"@semio-tech/ui-react": "export * from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔘️Button/🟦️.tsx\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🔨️modules/🏷️class-name-composition/🟦️.ts\";", "@semio-tech/framework": "export * from \"./🧰️framework/🔨️modules/🕹️interaction/👆️gesture/🟦️.ts\"; export * from \"./🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🧩️records/🟦️.ts\";", "@semio-tech/ui-contract/component": "export * from \"./🧰️framework/🔨️modules/🖱️ui/🧬️contract/🌱️values/🔤️text-chunks/🟦️.ts\";"};
 ports["@semio-tech/ui-react"]+=" export {useLabel} from \"./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🏷️Label/🟦️.tsx\";";
 ports["@semio-tech/ui-react"]+=" export {Surface} from \"./\ud83e\uddf0\ufe0fframework/\ud83d\udd28\ufe0fmodules/\ud83d\uddb1\ufe0fui/\ud83e\uddf1\ufe0felements/\ud83c\udf08\ufe0fSurface/\ud83d\udfe6\ufe0f.tsx\";";
 const bundle=await require("esbuild").build({
   stdin:{resolveDir:process.cwd(),loader:"tsx",contents:`
    import {initUiLocaleSync} from "./🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🟦️.ts";
    initUiLocaleSync(document.documentElement.lang);
    import {createRoot} from "react-dom/client";

    import {DocumentCloseDialog} from "./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚪️close-guard/🟦️.tsx";
    const root=createRoot(document.querySelector("main"));
    window.configure=({width,height,locale})=>{
      Object.assign(document.querySelector("main").style,{width:width+"px",height:height+"px",position:"relative"});
      root.render(<DocumentCloseDialog key={width} name={"Diagram".repeat(12)} locale={locale} failure={null} onKeep={()=>{}} onRetry={()=>{}} onSaveFile={async()=>true} onDiscard={()=>window.closedCount=(window.closedCount||0)+1}/>);
    };
   `},plugins:[{name:"editor-ports",setup(build){
    build.onResolve({filter:/^@semio-tech\//},args=>ports[args.path]?{path:args.path,namespace:"ports"}:undefined);
    build.onLoad({filter:/.*/,namespace:"ports"},args=>({contents:ports[args.path],resolveDir:process.cwd()}));
 }}],bundle:true,format:"esm",external:["node:*","bun","bun:*"],jsx:"automatic",write:false,define:{"process.env.NODE_ENV":'"production"'},logLevel:"silent",
 });
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 try {
  const runs=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/💾️saved-state/close-actions.json","utf8")).layouts;
  const page=await browser.newPage({viewport:{width:520,height:370}});
  await page.setContent('<!doctype html><html lang="en"><body><main></main></body></html>');
  await page.addScriptTag({type:"module",content:bundle.outputFiles[0].text});
  await page.waitForFunction(()=>!!window.configure);
  const errors=[];
  for(const row of runs){
    await page.evaluate(row=>window.configure(row),row);
    const list=page.getByRole("alertdialog");
    await page.waitForFunction(()=>document.querySelectorAll("button").length===3);
    const classes=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));
    await page.addStyleTag({content:compiler.build([...new Set(classes)])});
    await page.getByRole("button").nth(2).click({timeout:3000});
    await page.getByRole("button").nth(3).click({timeout:3000});
    const result=await list.evaluate(el=>{
      const a=el.getBoundingClientRect(),b=document.querySelector("main").getBoundingClientRect(),body=el.firstElementChild;
      return [a.left>=b.left,a.right<=b.right,a.top>=b.top,a.bottom<=b.bottom,body.scrollWidth<=body.clientWidth,el.scrollHeight<=el.clientHeight];
    });
    if(result.includes(false))errors.push([row,result]);
  }
  assert.deepEqual(errors,[]);
  assert.equal(await page.evaluate(()=>window.closedCount),runs.length);
  console.log(runs.length,"close layouts passed");
 } finally {await browser.close()}
}
run().catch(error=>{console.error(error);process.exitCode=1;});
