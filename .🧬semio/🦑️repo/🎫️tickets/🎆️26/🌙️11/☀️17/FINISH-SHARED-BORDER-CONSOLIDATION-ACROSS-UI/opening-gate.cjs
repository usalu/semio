const path=require("node:path"),fs=require("node:fs"),ts=require("typescript"),assert=require("node:assert/strict");
const [menu,theme,fixture]=["🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx", "🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛟️browser-recovery/🧪️tests/viewport.json"];
const modules={},read=p=>fs.readFileSync(p,"utf8");
for(const [id,file] of Object.entries({"react":"react","react/jsx-runtime":"react-jsx-runtime","scheduler":"scheduler","react-dom":"react-dom","react-dom/client":"react-dom-client"})){
 const pkg=file.startsWith("react-dom")?"react-dom":id.split("/")[0];
 modules[id]=read(path.join(path.dirname(require.resolve(pkg)),"cjs",file+".production.js"));
}
function include(file){
 if(file in modules)return file;
 if(file.startsWith("@"))return file;
 const id=path.basename(path.dirname(file));
 if(["👻️PanelGhost","📏️row-alignment","🎗️UiLabel","⚛️react","🔣️Icons","🌈️Surface","🏷️Label","🐚️ShellScope","🧭️flow-direction-context","🔘️trigger"].includes(id))return id;
 if(!fs.existsSync(file))throw Error(file);
 if(file.endsWith(".json")){modules[file]="module.exports={default:"+read(file)+"}";return file}
 if(!file.match(/\.tsx?$/))throw Error(file);
 modules[file]="";
 const code=ts.transpileModule(read(file),{fileName:file,compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText;
 modules[file]=code.replace(/require\("([^"]+)"\)/g,(_,raw)=>{const name=JSON.parse('"'+raw+'"');return "require("+JSON.stringify(include(name.startsWith(".")?path.resolve(path.dirname(file),name):name))+")"});
 return file;
}
const input=include(path.resolve("🧰️framework/🔨️modules/🖱️ui/🧱️elements/✏️Input/🟦️.tsx")),entry=include(path.resolve(menu));
const [uiSource,stateSource]=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛟️browser-recovery/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛟️browser-recovery/🟦️.ts"];
for(const [id,file] of Object.entries({documents:uiSource,states:stateSource})){
 const js=ts.transpileModule(read(file),{fileName:file,compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText;
 modules[id]=js.replace(/require\("([^"]+)"\)/g,(_,name)=>"require("+JSON.stringify(name.includes("jsx-runtime")?"react/jsx-runtime":name.includes("react-port")?"react":name.includes("ui-react")?"ui":name.includes("replay-refusal")?"labels":name.startsWith("./")?"states":"ports")+")");
}
async function main(){
 const compiler=await require("@tailwindcss/node").compile(read(theme),{base:path.dirname(path.resolve(theme)),onDependency:()=>{}});
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 const failures=[];
 try{
 for(const hasTouch of (process.argv.includes("--quick")?[false]:[false,true]))for(const row of JSON.parse(read(fixture)).layouts.slice(0,process.argv.includes("--quick")?1:undefined)){
  const {width,height}=row;
  const page=await browser.newPage({viewport:{width,height},hasTouch,deviceScaleFactor:1.5});
  page.on("pageerror",error=>failures.push(error.message.slice(0,180)));
  await page.route("https://editor.test/**",r=>r.fulfill({body:"<!doctype html>",contentType:"text/html"}));
  await page.goto("https://editor.test/");
  await page.setContent('<!doctype html><html lang="de"><body><main></main></body></html>');
  await page.evaluate(({modules,entry,row,input})=>{
   const cache={};
   function get(id){
    if(id in cache)return cache[id];
    if(!modules[id])throw Error("module "+id);
    const m={exports:{}};
    cache[id]=m.exports;
    Function("require","exports","module","process",modules[id])(get,m.exports,m,{env:{NODE_ENV:"production"}});
    return cache[id]=m.exports;
   }
   const react=get("react"),h=react.createElement;
   Object.assign(cache,{"⚛️react":{reactHostPort:react},"🔣️Icons":{Icon:()=>h("svg",{width:14,height:14})},"🌈️Surface":{useSurface:()=>null,useLevel:()=>"base",surfaceLevelAbove:()=>"menu",SurfaceScope:({children})=>children,surfaceFillClass:()=>""},"🏷️Label":{useLabel:key=>key},"🐚️ShellScope":{useShellFloatingSurfaceHost:()=>document.body,useShellScopeOptional:()=>null},"🧭️flow-direction-context":{useFlow:()=>({inline:"ltr"})},"🔘️trigger":{}});

   Object.assign(cache,{ui:{...get(entry),Button:({text,onClick})=>h("button",{"data-shared-border-cell":"",className:"px-single",onClick},text)},labels:{localizedLabelTextV1:(label,locale)=>label[locale]},ports:{useLastPictureShownV1:()=>false,lastPictureShownV1:{get:()=>false}}});
   const root=get("react-dom/client").createRoot(document.querySelector("main"));
   document.querySelector("main").style.height="100dvh";
   const opening=window.opening=get("states").createDocumentOpeningV1(()=>Date.now()-62000);
   window.keys=0;
   root.render(h(get("documents").DocumentOpeningGateV1,{locale:row.locale,appId:"app",folder:{},path:null,opening},h("button",{id:"canvas",onKeyDown:()=>window.keys++},"edit")));
  },{modules,entry,row,input});
  await page.waitForSelector("#canvas",{timeout:1800});
  const settle=()=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r()))));
  await page.focus("#canvas");
  await page.evaluate(()=>window.opening.loading("one",{original:new Uint8Array([1]),steps:1}));
  for(const phase of ["loading","failed"]){
   if(phase==="failed")await page.evaluate(()=>window.opening.failed("one",new Uint8Array([1])));
   await settle();
   const raw=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));
   await page.addStyleTag({content:compiler.build([...new Set(raw)])});await settle();
   const result=await page.evaluate(()=>{
    const gate=document.querySelector("[data-semio-document-opening]");
    const top=gate.querySelector("p").getBoundingClientRect().top;
    const bottom=Array.from(gate.querySelectorAll("button")).at(-1).getBoundingClientRect().bottom;
    const held=!!document.querySelector("#canvas").closest("[inert]");
    document.querySelector("#canvas").focus();
    return {held,focus:gate.contains(document.activeElement),scroll:top>=-1&&(bottom<=innerHeight+1||getComputedStyle(gate).overflowY==="auto"),width:gate.scrollWidth<=gate.clientWidth};
   });
   if(Object.values(result).some(v=>!v))failures.push({width,phase,...result});
  }
  await page.evaluate(()=>{
   const sibling=document.body.appendChild(document.createElement("input"));
   sibling.addEventListener("keydown",()=>window.keys++);
   sibling.dispatchEvent(new KeyboardEvent("keydown",{key:"a",bubbles:true}));
   window.opening.released("one");window.opening.loading("two");
  });await settle();
  await page.evaluate(()=>window.opening.opened("two"));await settle();
  const exit=await page.evaluate(()=>[window.keys,document.activeElement.id,!!document.querySelector("#canvas").closest("[inert]")]);
  if(JSON.stringify(exit)!==JSON.stringify([1,"canvas",false]))failures.push({exit});
  await page.close();
 }
 if(failures.length)throw Error(JSON.stringify(failures.slice(0,4)));
 console.log("Passed editor isolation and opening and recovery layouts");
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e.message.slice(0,480));process.exitCode=1});
