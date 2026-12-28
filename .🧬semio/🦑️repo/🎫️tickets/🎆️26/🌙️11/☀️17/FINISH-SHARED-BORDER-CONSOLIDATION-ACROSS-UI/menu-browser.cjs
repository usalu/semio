const path=require("node:path"),fs=require("node:fs"),ts=require("typescript"),assert=require("node:assert/strict");
const [menu,theme,fixture]=["🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🟦️.tsx", "🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css", "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/🧩️component/viewport.json"];
const modules={},read=p=>fs.readFileSync(p,"utf8");
for(const [id,file] of Object.entries({"react":"react","react/jsx-runtime":"react-jsx-runtime","scheduler":"scheduler","react-dom":"react-dom","react-dom/client":"react-dom-client"})){
 const pkg=file.startsWith("react-dom")?"react-dom":id.split("/")[0];
 modules[id]=read(path.join(path.dirname(require.resolve(pkg)),"cjs",file+".production.js"));
}
function include(file){
 if(file in modules)return file;
 const id=path.basename(path.dirname(file));
 if(["⚛️react","🔣️Icons","🌈️Surface","🏷️Label","🐚️ShellScope","🧭️flow-direction-context","🔘️trigger"].includes(id))return id;
 if(!fs.existsSync(file))throw Error(file);
 if(file.endsWith(".json")){modules[file]="module.exports={default:"+read(file)+"}";return file}
 if(!file.match(/\.tsx?$/))throw Error(file);
 modules[file]="";
 const code=ts.transpileModule(read(file),{fileName:file,compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText;
 modules[file]=code.replace(/require\("([^"]+)"\)/g,(_,raw)=>{const name=JSON.parse('"'+raw+'"');return "require("+JSON.stringify(include(name.startsWith(".")?path.resolve(path.dirname(file),name):name))+")"});
 return file;
}
const entry=include(path.resolve(menu));
async function main(){
 const compiler=await require("@tailwindcss/node").compile(read(theme),{base:path.dirname(path.resolve(theme)),onDependency:()=>{}});
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 const failures=[];
 try{
 for(const hasTouch of [false,true])for(const row of JSON.parse(read(fixture))){
  const {width,height}=row;
  const page=await browser.newPage({viewport:{width,height},hasTouch,deviceScaleFactor:1.5});
  page.on("pageerror",error=>console.error(error.stack.slice(0,320)));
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
   const items=Array.from({length:18},(_,i)=>({id:"row"+i,label:i===0?row.label:"Auswahl "+i,...(i===0?{children:[{id:"leaf",label:row.label}]}:i===2?{disabled:true,reason:row.label,shortcut:"Ctrl+K"}:{shortcut:"Ctrl+K"})}));
   get("react-dom/client").createRoot(document.querySelector("main")).render(h(get(entry).ContextMenuController,{open:true,position:{x:row.width-15,y:row.height-22},title:row.title,items,onOpenChange:()=>{}}));
  },{modules,entry,row});
  await page.waitForSelector("[role=menuitem]",{timeout:1700});
  const style=async()=>{const raw=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));await page.addStyleTag({content:compiler.build([...new Set(raw)])})};
  await style();
  for(const slot of ["context-menu-content","context-menu-submenu"]){
   if(slot.endsWith("submenu")){
    await page.locator("[role=menuitem]").first().focus();
    await page.keyboard.press("ArrowRight");
    await page.waitForSelector("[data-slot=context-menu-submenu]",{timeout:1200});
    await style();
   }
   const result=await page.evaluate(async slot=>{
    for(let i=0;i<8;i++)await new Promise(r=>requestAnimationFrame(r));
    const box=document.querySelector('[data-slot="'+slot+'"]'),menu=box.querySelector("[role=menu]"),rect=box.getBoundingClientRect();
    const rows=[...menu.querySelectorAll("[role=menuitem]")].map(x=>x.getBoundingClientRect());
    const reach=menu.scrollHeight-menu.clientHeight;
    const label=menu.querySelectorAll("[role=menuitem] span");
    return [Math.max(0,-rect.left,-rect.top,rect.right-innerWidth,rect.bottom-innerHeight),menu.scrollWidth-menu.clientWidth,Math.min(...rows.map(r=>r.height)),Math.max(0,...rows.slice(1).map((r,i)=>Math.abs(r.top-rows[i].bottom))),reach,Math.max(...Array.from(label,l=>l.scrollWidth-l.clientWidth)),Array.from(label).filter(l=>l.scrollWidth>l.clientWidth+1).map(l=>l.textContent.slice(0,14))];
   },slot);
   console.log(width,hasTouch,slot,result);
   const [off,overflow,min,gap,scroll,clip]=result;
   if(off>0.5||overflow||min<(hasTouch?44:24)||gap>0.1||clip>1||(!slot.endsWith("submenu")&&height<320&&!scroll))failures.push([width,hasTouch,slot]);
  }
  await page.keyboard.press("Escape");
  await page.waitForSelector("[data-slot=context-menu-submenu]",{state:"detached",timeout:1000});
  await page.keyboard.press("ArrowUp");
  await page.waitForFunction(()=>document.activeElement?.id==="row17",null,{timeout:1000});
  assert.ok(await page.evaluate(async()=>{
    await new Promise(r=>requestAnimationFrame(r));
    const row=document.activeElement,menu=row.closest('[role="menu"]');
    return row.getBoundingClientRect().bottom<=menu.getBoundingClientRect().bottom+0.5;
  }));
  await page.close();
 }
 }finally{await browser.close()}
 assert.deepEqual(failures,[]);
}
if(!process.argv.includes("--modules"))main().catch(e=>{console.error(e.message.slice(0,430));process.exitCode=1});
