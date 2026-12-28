const path=require("node:path"),fs=require("node:fs"),ts=require("typescript"),assert=require("node:assert/strict");
const [menu,theme,fixture]=["🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx", "🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🌤️view-environment/cases.json"];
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
const entry=include(path.resolve(menu));
for(const [id,file] of Object.entries({"../../../🛠️ShellHelpers/🎛️surface-controls/🟦️.ts":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎛️surface-controls/🟦️.ts","transport": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/⏯️transport/🟦️.ts", "labels": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🌐️labels/🟦️.ts", "rig": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🟦️.tsx", "bar": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🎛️transport-bar/🟦️.tsx", "editor": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts"})){
 modules[id]=ts.transpileModule(read(file),{fileName:file,compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText;
}
async function main(){
 const compiler=await require("@tailwindcss/node").compile(read(theme),{base:path.dirname(path.resolve(theme)),onDependency:()=>{}});
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 const failures=[];
 try{
 for(const hasTouch of [false,true])for(const row of JSON.parse(read(fixture)).layouts){
  const {width,height}=row;
  const page=await browser.newPage({viewport:{width,height},hasTouch,deviceScaleFactor:1.5});
  page.on("pageerror",error=>failures.push(error.message.slice(0,120)));
  await page.setContent('<!doctype html><html lang="de"><body><main></main></body></html>');
  await page.evaluate(({modules,entry,row})=>{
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

   const lane={clips:[{id:"walk",duration:2,name:"Travel",disabled:null}],cameras:[{id:"side",name:"Side"}]};
   const slot={"data-shared-border-cell":""};
   const ui={...get(entry),glassClass:"",Button:({id,text,title,onClick,disabled})=>h("button",{...slot,id,title,disabled,onClick,className:"h-medium min-w-[24px]"},text??"◉"),
    Select:({children})=>children,SelectTrigger:({id,className})=>h("button",{...slot,id,className},"Kamera"),SelectContent:()=>null,SelectItem:()=>null,SelectValue:()=>null,Slider:({id,className})=>h("input",{...slot,id,type:"range",className})};
   Object.assign(cache,{"../../⚛️react-port/🟦️.ts":react,"../../../⚛️react-port/🟦️.ts":react,"@semio-tech/ui-react":ui,"../../⌨️editor-input/🟦️.ts":get("editor"),"./🧬️lane/🟦️.ts":{readRigLane:()=>({lane})},"../🧬️lane/🟦️.ts":{},"./🎭️stage/🟦️.ts":{rigAwaitsStage:()=>false},"./⏯️transport/🟦️.ts":get("transport"),"../⏯️transport/🟦️.ts":get("transport"),"../🌐️labels/🟦️.ts":get("labels")});
   cache["../../🛠️ShellHelpers/🎛️surface-controls/🟦️.ts"]=get("../../../🛠️ShellHelpers/🎛️surface-controls/🟦️.ts");
   cache["./🎛️transport-bar/🟦️.tsx"]=get("bar");
   const host=document.querySelector("main");host.tabIndex=0;host.style.cssText="position:relative;width:100%;height:100dvh";
   get("react-dom/client").createRoot(host).render(h(get("rig").WorldRig,{drawable:true,keyBound:()=>window.bound,hostRef:{current:host},groupRef:{current:null},rigJson:"{}",locale:row.locale}));
  },{modules,entry,row});
  await page.waitForSelector("[data-slot=rig-transport]",{timeout:1700});
  const raw=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));
  await page.addStyleTag({content:compiler.build([...new Set(raw)])});
  await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r()))));
  const result=await page.evaluate(()=>{
   const root=document.querySelector("[data-slot=rig-transport]"),host=document.querySelector("main");
   const send=(key,code,claimed=false)=>{const event=new KeyboardEvent("keydown",{key,code,cancelable:true,bubbles:true});if(claimed)event.preventDefault();host.dispatchEvent(event);return event.defaultPrevented};
   host.focus();
   const fit=send("f","KeyF"),play=root.querySelector("[id$='-play']");
   const initial=play.title;
   send(" ","Space",true);
   window.bound=true;
   const bound=send(" ","Space");
   window.bound=false;
   window.toggle=()=>send(" ","Space");
   return {initial,fit,bound,sizes:[innerWidth,document.documentElement.scrollWidth,root.clientWidth,root.scrollWidth,...[...root.children].map(c=>[c.tagName,c.offsetLeft,c.offsetWidth])],overflow:document.documentElement.scrollWidth>innerWidth||root.scrollWidth>root.clientWidth,shared:root.hasAttribute("data-shared-border-cells"),gap:parseFloat(getComputedStyle(root).gap)||0};
  });
  const button=page.locator("[id$='-play']");
  await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>r())));
  const claimed=await button.getAttribute("title");
  const toggled=await page.evaluate(()=>window.toggle());
  await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>r())));
  const after=await button.getAttribute("title");
  if(result.initial!==claimed||!toggled||after===claimed||result.bound||result.fit||result.overflow||result.gap||!result.shared)failures.push({width,hasTouch,...result,claimed,toggled,after});
  await page.close();
 }
 if(failures.length)throw Error(JSON.stringify(failures.slice(0,2)));
 console.log("Passed rig layout and shortcut ownership across six viewports");
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e.message.slice(0,480));process.exitCode=1});
