const path=require("node:path"),fs=require("node:fs"),ts=require("typescript"),assert=require("node:assert/strict");
const [menu,theme,fixture]=["🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx", "🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗃️browser-documents/🧪️tests/viewport.json"];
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
const [uiSource,stateSource]=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗃️browser-documents/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗃️browser-documents/🟦️.ts"];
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

   Object.assign(cache,{ui:get(entry),labels:{localizedLabelTextV1:(label,locale)=>label[locale]},ports:{browserDocumentKeyV1:(path,id)=>path+"\n"+id}});
   const folder={list:()=>new Promise(resolve=>window.calls.push(resolve)),observe:f=>{window.changed=f;return ()=>{}},rename:async()=>{throw Error("rename")},remove:async key=>{window.removals.push(key);throw Error("remove")},read:async()=>undefined};
   window.calls=[];window.removals=[];
   const root=get("react-dom/client").createRoot(document.querySelector("main"));
   window.mount=path=>root.render(h(get("documents").BrowserDocumentsV1,{locale:row.locale,state:"saved",appId:"app",folder,path,openId:"a",edited:false}));
   window.mount("one");
  },{modules,entry,row,input});
  await page.waitForFunction(()=>window.calls?.length===1,null,{timeout:1500});
  await page.evaluate(()=>{window.changed({kind:"changed"});window.calls[1](Array.from({length:20},(_,i)=>({key:String(i),documentId:String(i),name:"Dokument".repeat(12)+i})))});
  const action=id=>page.locator('[data-semio-browser-document-action="'+id+'"]').first();
  const items=page.locator("[data-semio-browser-document]");
  const settle=()=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r()))));
  await settle();
  await action("list").click({timeout:1500});
  await settle();
  const style=async()=>{const raw=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));await page.addStyleTag({content:compiler.build([...new Set(raw)])});await settle()};
  await style();
  const check=async phase=>{
   const layout=await page.evaluate(()=>{
    const root=document.querySelector("[data-semio-browser-documents]");
    const buttons=[...root.querySelectorAll("button")];
    return {overflow:root.scrollWidth>root.clientWidth||document.documentElement.scrollWidth>innerWidth, height:Math.min(...buttons.map(b=>b.getBoundingClientRect().height)),gaps:[...root.querySelectorAll("*")].some(e=>getComputedStyle(e).display==="flex"&&parseFloat(getComputedStyle(e).gap)>0),scroll:[root,...root.querySelectorAll("*")].some(e=>e.scrollHeight>e.clientHeight&&getComputedStyle(e).overflowY==="auto")};
   });
   if(layout.overflow||layout.gaps||!layout.scroll||layout.height<(hasTouch?44:24))failures.push({phase,width,hasTouch,...layout});
  };
  await check("list");
  for(const name of ["rename","delete"]){
   await action(name).click({timeout:1600});await style();await check(name);
   const expected=name==="rename"?"input":"[data-semio-browser-document-action=cancel]";
   if(!await page.evaluate(selector=>document.activeElement.matches(selector),expected))failures.push("focus "+name);
   await page.keyboard.press("Escape");await settle();
   if(await action("cancel").count()||!await action(name).evaluate(element=>document.activeElement===element).catch(()=>false))failures.push("escape "+name);
   if(await action("cancel").count())await action("cancel").click({timeout:1600});
  }
  const errors=JSON.parse(read(fixture)).errors[row.locale];
  for(const [name,submit] of [["rename","keep-name"],["remove","confirm-delete"],["download",null]]){
   await action(name==="remove"?"delete":name).click({timeout:1800});
   if(submit)await action(submit).click({timeout:1800});
   await settle();
   if(await page.locator("[role=alert]").first().textContent({timeout:180}).catch(()=>null)!==errors[name])failures.push("missing notice "+name);
  }
  await page.evaluate(()=>window.calls[0]([{key:"old",name:"old",documentId:"old"}]));await settle();
  if(await items.count()!==20)failures.push("stale reply");
  await page.evaluate(()=>{
   window.removals=[];
   window.pending=(path,id,key)=>sessionStorage.setItem(JSON.stringify(["semio.browser-documents.remove","app",path]),JSON.stringify({name:"old",documentId:id,key}));
   window.pending("three","id","three\nid");window.pending("two","id","one\nid");
   window.mount("two");
  });await settle();
  if(await page.evaluate(()=>window.removals.length))failures.push("foreign removal");
  await page.evaluate(()=>window.mount("three"));await settle();
  if(await page.evaluate(()=>window.removals.join())!=="three\nid")failures.push("expected one matching request");
  if(await items.count())failures.push("previous folder still visible");
  await page.close();
 }
 if(failures.length)throw Error(JSON.stringify(failures.slice(0,5)));
 console.log("Passed list, rename, delete, failure notices, stale replies and folder change");
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e.message.slice(0,540));process.exitCode=1});
