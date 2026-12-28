const fs=require("node:fs"),path=require("node:path"),ts=require("typescript"),assert=require("node:assert/strict");
const cases=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧪️tests/🧫️fixtures/overlay-placement.json"));
const ui="🧰️framework/🔨️modules/🖱️ui",elements=ui+"/🧱️elements";
const modules={};
for(const [id,file] of Object.entries({"react":"react","react/jsx-runtime":"react-jsx-runtime","scheduler":"scheduler","react-dom":"react-dom","react-dom/client":"react-dom-client"})){
 const pkg=file.startsWith("react-dom")?"react-dom":id.split("/")[0];
 modules[id]=fs.readFileSync(path.join(path.dirname(require.resolve(pkg)),"cjs",file+".production.js"),"utf8");
}
for(const [id,file] of Object.entries({
 container:"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎛️control-port/container.tsx",
 preview:"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost/🖼️preview/🟦️.tsx",
 palette:"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost/🗃️palette/🟦️.tsx",
 "../../📍️PaneOverlay/🟦️.tsx":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📍️PaneOverlay/🟦️.tsx",
 dag:"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🖼️dag-overlays/🟦️.tsx",
 rows:elements+"/🪢️SharedBorderRow/🟦️.tsx",
 fold:elements+"/↕️Collapsible/🟦️.tsx",
 "../🗂️WindowChrome/shared-border.ts":elements+"/🗂️WindowChrome/shared-border.ts",
 "../🔲️WindowFrame/shared-border.ts":elements+"/🔲️WindowFrame/shared-border.ts",
 "../../🔨️modules/📏️border-presentation/🟦️.ts":ui+"/🔨️modules/📏️border-presentation/🟦️.ts",
 "../../🔨️modules/🏷️class-name-composition/🟦️.ts":ui+"/🔨️modules/🏷️class-name-composition/🟦️.ts"
})){
 modules[id]=ts.transpileModule(fs.readFileSync(file,"utf8"),{fileName:file,compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText;
}
async function run(){
 const theme=path.resolve(ui,"🧵️styles/🎨️.css");
 const compiler=await require("@tailwindcss/node").compile(fs.readFileSync(theme,"utf8"),{base:path.dirname(theme),onDependency:()=>{}});
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 try{
 for(const deviceScaleFactor of [1,1.5,2])for(const hasTouch of [false,true]){
  const page=await browser.newPage({hasTouch,deviceScaleFactor});
  page.setDefaultTimeout(4000);
  page.on("pageerror",error=>console.error(error.message));
  await page.setContent('<main class="semio-scope" style="position:relative;height:360px;--border-normal-color:black;--border-element-color:black"></main><section class="semio-scope" data-slot="window-dead-line-scroll" style="position:relative;height:265px;--border-normal-color:black;--border-element-color:black"></section>');
  await page.evaluate(({cases,modules})=>{
   const frame={WINDOW_FRAME_PATH_INSET:1,WINDOW_FRAME_CHIP_EPSILON:0.5};
   const cache={"../🌈️Surface/🟦️.tsx":{SurfaceScope:({children})=>children,useLevel:()=>"base",surfaceLevelAbove:()=>"chip",surfaceFillClass:()=>"glass"},
    "../🔲️WindowFrame/🟦️.tsx":frame,"./🟦️.tsx":frame,"../🐚️ShellScope/🟦️.tsx":{useShellScopeOptional:()=>null},"../../🔨️modules/🏷️class-name-composition/🪆️slot/🟦️.tsx":{},"../../🔨️modules/🖱️interaction-presentation/🟦️.ts":{}};
   const get=id=>{
    if(cache[id])return cache[id];
    if(!modules[id])throw Error(id);
    const m={exports:{}};
    Function("require","module","exports",modules[id])(get,m,m.exports);
    return cache[id]=m.exports;
   };
   const react=get("react"),h=react.createElement,rows=get("rows");
   cache["../../⚛️react-port/🟦️.ts"]=react;
   cache["@semio-tech/ui-react"]={...rows,...get("fold"),...get("../../🔨️modules/🏷️class-name-composition/🟦️.ts"),Icon:()=>h("svg",{width:16,height:16}),useUiDriverDragSurface:()=>true,useNativeDragArm:()=>({armed:false})};
   cache["../📐️layout-accessibility/🟦️.tsx"]={accessibilityAriaProps:()=>({props:{}}),layoutSpecStyle:()=>({}),styleSpecDataAttributes:()=>({})};
   cache["../🔤️display-views/🟦️.tsx"]={activityBorderClass:()=>""};
   cache["../🌉️scene-host-contract/🟦️.ts"]={};
   for(const dep of ["../../📐️Canvas2dHost/📏️backing-store/🟦️.ts","@semio-tech/framework","@semio-tech/framework/packs","../🔤️canvas-labels/🟦️.ts","../🧰️graph-core/🟦️.ts"])cache[dep]={};
   cache["../🎥️camera/🟦️.ts"]={NODE_GRAPH_ZOOM_MIN:0.05,NODE_GRAPH_ZOOM_MAX:8};
   Object.assign(cache["@semio-tech/ui-react"],{Slider:()=>h("div"),useLabel:key=>key});
   const {PaneOverlay,placePaneOverlay}=get("../../📍️PaneOverlay/🟦️.tsx");
   const dag=get("dag"),root=get("react-dom/client").createRoot(document.querySelector("main"));
   window.actions=[];let sequence=0;
   window.place=({w,h:height,x,y,zoom})=>{
    const row={...cases.slider,x:(x-w/2)/zoom,y:(y-height/2)/zoom};
    const children=[
     h(dag.GraphNoteEditor,{label:"Note",text:"A long note ".repeat(120),at:{x,y},onClose:()=>{}}),
     h(dag.SelectionAlignChrome,{bounds:{x,y,width:120,height:50},onAlign:value=>window.actions.push(value)}),
     h(dag.GraphSliderOverlays,{scopeId:"doc",stateJson:JSON.stringify({camera:{x:0,y:0,zoom},sliders:[row]}),logicalW:w,logicalH:height,editable:true,editRequest:{widgetId:row.widgetId,sequence:++sequence},onSliderChange:()=>{}}),
     h(PaneOverlay,{passive:true,width:"max-content",placement:"above",ref:node=>{if(node)placePaneOverlay(node,{x:Math.max(0,x),y});}},h("div",{"data-shared-border-cell":"",className:"truncate min-w-0 max-w-56 px-single py-1"},"A very long map feature name".repeat(4)))
    ];
    root.render(children.map((child,index)=>h("div",{key:index,role:"application",tabIndex:0,style:{position:"relative",overflow:"hidden",width:w,height}},child)));
   };
   window.place(cases.cases[0]);
  },{cases,modules});
  await page.waitForSelector("input");
  const raw=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));
  await page.addStyleTag({content:compiler.build([...new Set(raw)])});
  for(const sample of cases.cases){
   const result=await page.evaluate(async sample=>{
    window.place(sample);
    const settle=async()=>{for(let i=0;i<4;i++)await new Promise(requestAnimationFrame)};
    await settle();
    const panes=[...document.querySelectorAll("main > div")];
    const inside=(element,root)=>{
     const a=element.getBoundingClientRect(),b=root.getBoundingClientRect();
     return a.left>=b.left-.6&&a.right<=b.right+.6&&a.top>=b.top-.6&&a.bottom<=b.bottom+.6&&a.width>0&&a.height>0;
    };
    const note=panes[0].querySelector("textarea"),numeric=panes[2].querySelector("input");
    const buttons=[...panes[1].querySelectorAll("button")];
    const label=panes[3].querySelector("[data-shared-border-frame]");
    const fits=[inside(note,panes[0]),inside(numeric,panes[2]),inside(label,panes[3]),getComputedStyle(label).pointerEvents==="none"&&getComputedStyle(label).visibility==="visible"];
    const reach=buttons.map(button=>{button.focus();return document.activeElement===button&&inside(button,panes[1]);});
    const noteScroll=note.scrollHeight>note.clientHeight;
    const painted=panes.map(pane=>!!pane.querySelector("svg[data-shared-border-overlay] path[d]"));
    const gaps=buttons.slice(1).map((button,i)=>{
     const prev=buttons[i].getBoundingClientRect(),rect=button.getBoundingClientRect();
     return Math.abs(rect.top===prev.top?rect.left-prev.right:rect.top-prev.bottom);
    });
    return {fits,reach,painted,noteScroll,gaps};
   },sample);
   assert.ok(result.fits.every(Boolean)&&result.reach.length===6&&result.reach.every(Boolean)&&result.painted.every(Boolean)&&result.noteScroll&&result.gaps.every(v=>v<.6),JSON.stringify({sample,result}));
  }
  console.log("Graph overlay cases passed",cases.cases.length,deviceScaleFactor,hasTouch);
  await page.close();
 }
 }finally{await browser.close()}
}
run().catch(e=>{console.error(e);process.exitCode=1});
