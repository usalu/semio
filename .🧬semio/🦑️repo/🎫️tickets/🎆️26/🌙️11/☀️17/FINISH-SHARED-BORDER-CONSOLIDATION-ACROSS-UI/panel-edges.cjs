const path=require("node:path"), fs=require("node:fs"), assert=require("node:assert/strict");
const read=file=>fs.readFileSync(file,"utf8");
const fixture=JSON.parse(read("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🧪️tests/📐️panel-fit/edges.json"));
const ui="🧰️framework/🔨️modules/🖱️ui";
const resize=JSON.parse(read("🧰️framework/🔨️modules/🖱️ui/🧱️elements/↔️ResizeHandle/🧪️tests/resize.json"));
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
    const tabs=[singleTreeLeaf({id:"edit",name:"Bearbeiten",icon:()=>null,order:0,tree:{sections:[{id:"item",label:"Menü",items:[{id:"name",label:"Name",actions:[]}]}]}})];
    window.openPanel=(anchor,size,kind="panel")=>{
      const props={anchor,size,minSize:200,maxSize:600,onSizeChange:value=>window.openPanel(anchor,value,kind)};
      root.render(<ShellScopeProvider scope={scope}>{kind==="panel"
        ? <Panel key={anchor} {...props} visible activeTabPath={["edit"]} tabs={tabs} tabBarHost="panel" />
        : <PaneHost><Pane {...props} id="editing" icon="app-window" label={uiDataLabel("Bearbeiten")} folded={false}><div style={{height:120}}>Inhalt</div></Pane></PaneHost>}
      </ShellScopeProvider>);
    };
    window.openPanel("top-left",300);
  `},bundle:true,jsx:"automatic",write:false,define:{"process.env.NODE_ENV":'"production"'},logLevel:"silent",
 });
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 const failures=[];
 try {
  const page=await browser.newPage({viewport:{width:1280,height:660}});
  page.on("pageerror",error=>failures.push(error.message));
  await page.setContent('<!doctype html><html><body class="semio-scope"><main style="position:fixed;left:35px;top:50px;width:1200px;height:540px"></main><aside></aside></body></html>');
  await page.addScriptTag({content:bundle.outputFiles[0].text});
  await page.waitForSelector("[data-slot=panel]",{state:"attached",timeout:3500});
  const settle=async()=>{
    const classes=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));
    await page.addStyleTag({content:compiler.build([...new Set(classes)])});
    await page.waitForTimeout(190);
  };
  await settle();
  for(const anchor of fixture.anchors){
    await page.evaluate(({anchor,request})=>window.openPanel(anchor,request),{anchor,request:fixture.request});
    await settle();
    for(const width of fixture.hosts){
      const issues=await page.evaluate(async({width,anchor,edgePx})=>{
        const host=document.querySelector("main");
        host.style.width=width+"px";
        await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
        const box=host.getBoundingClientRect(), panel=document.querySelector("[data-slot=panel]").getBoundingClientRect();
        const errors=[];
        if(panel.left<box.left-.51 || panel.right>box.right+.51 || panel.top<box.top-.51 || panel.bottom>box.bottom+.51)errors.push("outside");
        for(const edge of anchor.split("-"))if(edge!=="middle" && Math.abs(Math.abs(panel[edge]-box[edge])-edgePx)>.51)errors.push(edge);
        return errors;
      },{width,anchor,edgePx:fixture.edgePx});
      if(issues.length)failures.push([anchor,width,issues]);
    }
  }
  for(const kind of ["panel","pane"])for(const test of resize.cases){
    await page.evaluate(({kind,test,initial})=>{
      document.querySelector("main").style.width="1200px";
      window.openPanel(test.anchor,initial,kind);
    },{kind,test,initial:resize.initial});
    await settle();
    const handle=page.getByRole("separator",{name:"Bearbeiten"}).nth(test.index);
    const box=await handle.boundingBox({timeout:2000});
    assert.ok(box && box.width>0 && box.height>0,kind+" "+test.anchor+" "+JSON.stringify(box));
    const x=box.x+box.width/2,y=box.y+box.height/2;
    await page.mouse.move(x,y);
    await page.mouse.down();
    await page.mouse.move(x+test.overshoot,y);
    await page.mouse.up();
    await page.waitForTimeout(70);
    const actual=Number(await handle.getAttribute("aria-valuenow"));
    if(actual!==test.limit)failures.push([kind,test.anchor,test.side,actual,test.limit]);
    await handle.press("Home");
    assert.ok(await handle.evaluate(el=>el===document.activeElement && el.matches(":focus-visible") && getComputedStyle(el).backgroundColor !== "rgba(0, 0, 0, 0)"),"keyboard focus "+kind+" "+test.anchor);
    assert.equal(Number(await handle.getAttribute("aria-valuenow")),resize.min);
    await handle.press("End");
    assert.equal(Number(await handle.getAttribute("aria-valuenow")),resize.max);
  }
  console.log("Drags",2*resize.cases.length);
  console.log("Positions",fixture.hosts.length*fixture.anchors.length,"failures",failures.length);
  assert.deepEqual(failures,[]);
 }finally{await browser.close()}
}
run().catch(e=>{console.error(e.message.slice(0,1200));process.exitCode=1});
