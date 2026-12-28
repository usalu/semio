const path=require("node:path"), fs=require("node:fs"), assert=require("node:assert/strict");
const read=file=>fs.readFileSync(file,"utf8");
const fixture=JSON.parse(read("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧭️PanelTabBar/compact.json"));
const labels=JSON.parse(read("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧭️PanelTabBar/wrap.cases.json")).strips;
const ui="🧰️framework/🔨️modules/🖱️ui";
const theme=ui+"/🧵️styles/🎨️.css";
async function run(){
 const compiler=await require("@tailwindcss/node").compile(read(theme),{base:path.dirname(path.resolve(theme)),onDependency(){}});
 const bundle=await require("esbuild").build({
  stdin:{resolveDir:process.cwd(),loader:"tsx",contents:`
    import {createRoot} from "react-dom/client";
    import {Panel} from "./${ui}/🧱️elements/🖼️Panel/🟦️.tsx";
    import {ShellScopeProvider,createShellScope} from "./${ui}/🧱️elements/🐚️ShellScope/🟦️.tsx";
    import {Pane,PaneHost} from "./${ui}/🧱️elements/📌️WindowPane/🟦️.tsx";
    import {singleTreeLeaf} from "./${ui}/🧱️elements/🧭️PanelTabBar/🟦️.tsx";
    import {createMemoryStoragePort} from "./${ui}/🔨️modules/🗄️storage-port/🟦️.ts";
    import {uiDataLabel} from "./${ui}/🧱️elements/🎗️UiLabel/🟦️.tsx";
    const scope=createShellScope({storage:createMemoryStoragePort(),initialLocale:"de"});
    scope.rootRef.current=document.body;
    scope.portalLayerRef.current=document.querySelector("aside");
    const root=createRoot(document.querySelector("main"));
    window.openPanel=(anchor,size,names)=>{
      const tabs=names.map((name,i)=>singleTreeLeaf({id:"tab"+i,name,icon:()=>null,order:i,tree:{sections:[{id:"item",label:name,defaultOpen:true,items:Array.from({length:${fixture.items}},(_,n)=>({id:"item"+n,label:"Row "+n,actions:[]}))}]}}));
      root.render(<ShellScopeProvider scope={scope}><Panel key={anchor+size+names[0]} anchor={anchor} size={size} minSize={120} maxSize={600} visible activeTabPath={["tab"+(names.length-1)]} tabs={tabs} tabBarHost="panel" /></ShellScopeProvider>);
    };
  `},bundle:true,jsx:"automatic",write:false,define:{"process.env.NODE_ENV":'"production"'},logLevel:"silent",
 });
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 const failures=[];
 try {
  const page=await browser.newPage({viewport:{width:1280,height:660}});
  page.on("pageerror",error=>failures.push(error.message));
  await page.setContent('<!doctype html><html><body class="semio-scope"><main style="position:fixed;left:35px;top:50px;width:1200px;height:540px"></main><aside></aside></body></html>');
  await page.addScriptTag({content:bundle.outputFiles[0].text});
  const settle=async()=>{
    const classes=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));
    await page.addStyleTag({content:compiler.build([...new Set(classes)])});
    await page.waitForTimeout(190);
  };
  for(const {locale,tabs} of labels) for(const anchor of fixture.anchors) for(const host of fixture.hosts){
    await page.evaluate(({anchor,host,tabs})=>{
      const main=document.querySelector("main");
      Object.assign(main.style,{width:host.width+"px",height:host.height+"px"});
      window.openPanel(anchor,host.width,tabs);
    },{anchor,host,tabs});
    await page.waitForSelector("[data-slot=panel-tab-button]",{timeout:5000});
    await settle();
    const geometry=await page.evaluate(()=>{
      const slot=s=>document.querySelector('[data-slot="'+s+'"]');
      const box=el=>{const b=el.getBoundingClientRect();return [b.x,b.y,b.width,b.height,el.scrollHeight].map(Math.round)};
      const regions=["panel","panel-tabs","panel-content","scroll-area","scroll-area-viewport"];
      const tabs=[...document.querySelectorAll("[data-slot=panel-tab-button]")];
      return [...regions.map(s=>box(slot(s))),box(tabs.at(-1)),slot("panel-content").innerText.slice(0,20)]
    });
    const name=locale+" "+anchor+" "+host.width;
    const state=await page.evaluate(()=>{
      const chip=document.querySelector("[data-window-frame-chip]");
      const panel=document.querySelector("[data-slot=panel]");
      const buttons=[...panel.querySelectorAll("[data-slot=panel-tab-button]")];
      const active=buttons.at(-1);
      const visible=el=>{
        const {left,top,width,height}=el.getBoundingClientRect();
        const rect=chip.getBoundingClientRect();
        return top>=rect.top-1 && top+height<=rect.bottom+1 && el.contains(document.elementFromPoint(left+width/2,top+height/2));
      };
      const isActiveVisible=visible(active);
      const positions=buttons.map(button=>{button.focus();return [Math.round(button.getBoundingClientRect().top-chip.getBoundingClientRect().top),chip.scrollTop,visible(button)]});
      const reachable=positions.every(p=>p[2]);
      const frame=chip.closest("[data-window-frame]");
      const fromTop=chip.dataset.dock==="top";
      const rect=chip.getBoundingClientRect();
      const bounds=frame.getBoundingClientRect();
      const clearance=getComputedStyle(frame).getPropertyValue(fromTop?"--window-frame-top-clearance":"--window-frame-bottom-clearance");
      return {positions,scroll:chip.scrollHeight,isActiveVisible,reachable,body:bounds.height-rect.height,row:active.offsetHeight,cap:rect.height,clearance:parseFloat(clearance),edge:fromTop?rect.top-bounds.top:bounds.bottom-rect.bottom};
    });
    if(!state.isActiveVisible || !state.reachable || state.body<fixture.minimumBodyRows*state.row || Math.abs(state.clearance-state.cap)>1 || Math.abs(state.edge)>1)failures.push({name,state});
    if(host.width===146)console.log(name,JSON.stringify(state));
  }
  assert.deepEqual(failures,[]);
 }finally{await browser.close()}
}
run().catch(e=>{console.error(e.message.slice(0,1200));process.exitCode=1});
