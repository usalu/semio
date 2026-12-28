const fs=require("node:fs"),path=require("node:path"),ts=require("typescript"),assert=require("node:assert/strict");
const cases=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️editor-controls/documents.json"));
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
 rows:elements+"/🪢️SharedBorderRow/🟦️.tsx",
 fold:elements+"/↕️Collapsible/🟦️.tsx",
 "../🗂️WindowChrome/shared-border.ts":elements+"/🗂️WindowChrome/shared-border.ts",
 "../🔲️WindowFrame/shared-border.ts":elements+"/🔲️WindowFrame/shared-border.ts",
 "../../🔨️modules/📏️border-presentation/🟦️.ts":ui+"/🔨️modules/📏️border-presentation/🟦️.ts",
 "../../🔨️modules/🏷️class-name-composition/🟦️.ts":ui+"/🔨️modules/🏷️class-name-composition/🟦️.ts"
})){
 modules[id]=ts.transpileModule(fs.readFileSync(file,"utf8"),{fileName:file,compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText;
}
const body=fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost/🟦️.tsx","utf8");
const cardSource='import {useId} from "react";import {Button,cn,DragHandle,Icon,SharedBorderRow,SharedBorderRowCell,useLabel,sharedBorderlessBoxProps} from "@semio-tech/ui-react";import {BlockPreview} from "preview";'+body.slice(body.indexOf("const TOUCH_TARGET"),body.indexOf("function EmptyStep"))+'export {BlockCard};';
modules.card=ts.transpileModule(cardSource,{fileName:"card.tsx",compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText;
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
   const frameOf=(role,children)=>h(get("container").UiContainerFrame,{id:role,row:true,record:{id:role,key:role,component:{type:"container",role},layout:{kind:"stack",axis:role==="form"?"vertical":"horizontal",wrap:true},accessibility:{label:role},style:{}}},children);
   const fields=Array.from({length:10},(_,i)=>h(rows.SharedBorderRowCell,{key:i},h("p",null,"Frage "+i+" Eingabemöglichkeiten")));
   fields.push(react.cloneElement(frameOf("toolbar",["Zurück","Zwischenspeichern","Weiter"].map(label=>h("button",{"data-shared-border-cell":"",key:label},label))),{key:"bar"}));
   get("react-dom/client").createRoot(document.querySelector("section")).render(frameOf("form",fields));
   Object.assign(cache["@semio-tech/ui-react"],{useLabel:key=>key,sharedBorderlessBoxProps:{"data-shared-border-frame":"","data-shared-border-edges":""},Button:props=>h("button",{"data-shared-border-frame":"","aria-label":props["aria-label"],className:props.className},"+"),DragHandle:props=>h("button",{"data-shared-border-cell":"",className:props.className},"≡")});
   const cards=cases.preview.controls.map((control,i)=>h(get("card").BlockCard,{key:i,block:{id:String(i),required:true,badges:[{id:"id",label:cases.preview.badge}],preview:{control,options:cases.preview.options,placeholder:cases.preview.title}},kindName:control,api:{surfaceDrag:false,active:true,title:cases.preview.title}}));
   const palette=Array.from({length:9},(_,i)=>cases.palette.map(e=>({...e,blockKind:e.blockKind+i,group:e.group?e.group+i:undefined}))).flat();
   get("react-dom/client").createRoot(document.querySelector("main")).render(
    h("div",{className:"semio-block-list-viewport h-full min-h-0 min-w-0 w-full"},
    h(rows.SharedBorderRow,{className:"semio-block-list-host h-full min-h-0 w-full"},
     h("div",{"data-block-list-scroll":"","data-shared-border-cell":"",className:"min-h-0 min-w-0 flex-1 overflow-auto"},cards),
     h(get("palette").BlockPalette,{palette,targetStepId:"identity",onAdd:()=>{}}))));
  },{cases,modules});
  await page.waitForSelector("[data-block-kind]");
  const raw=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));
  await page.addStyleTag({content:compiler.build([...new Set(raw)])});
  await page.waitForFunction(()=>document.getAnimations().every(a=>a.playState!=="running"||a.effect.getTiming().iterations===Infinity));
  for(const width of cases.widths){
   await page.evaluate(width=>document.querySelectorAll("main,section").forEach(e=>e.style.width=width+"px"),width);
   await page.waitForFunction(()=>!!document.querySelector("svg[data-shared-border-overlay] path[d]"));
   for(const scroll of [0,71]){
   const result=await page.evaluate(async scroll=>{
    document.querySelector("[data-block-palette-scroll]").scrollTop=scroll;
    document.querySelector("section").scrollTop=scroll;
    await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
    await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
    const pane=document.querySelector("[data-block-palette-scroll]"),p=pane.getBoundingClientRect(),l=document.querySelector("[data-block-list-scroll]").getBoundingClientRect();
    const buttons=[...pane.querySelectorAll("button")];
    const form=document.querySelector("section"),bar=form.querySelector("[role=toolbar]");
    const actions=[...bar.querySelectorAll("button")].map(b=>b.getBoundingClientRect());
    const seams=actions.slice(1).map((b,i)=>b.top===actions[i].top?b.left-actions[i].right:b.top-actions[i].bottom);
    const borders=[...pane.closest(".semio-block-list-host").querySelectorAll("svg[data-shared-border-overlay] path")];
    const vertical=p.top===l.top;
    const intervals=borders.map(path=>path.getBoundingClientRect()).filter(r=>vertical?r.width<1&&Math.abs(r.left-p.left)<=1:r.height<1&&Math.abs(r.top-p.top)<=1).map(r=>vertical?[r.top,r.bottom]:[r.left,r.right]);
    const body=document.querySelector("[data-block-list-scroll]");
    const titleWidth=body.querySelector("[data-bl-focus]").getBoundingClientRect().width;
    const bodyOverflow=body.scrollWidth-body.clientWidth;
    const start=vertical?p.top:p.left,end=vertical?p.bottom:p.right;
    const counts=[];
    for(let i=start+1.5;i<end-1;i++)counts.push(intervals.filter(([a,b])=>a<=i&&i<b).length);
    return {bodyOverflow,titleWidth,position:pane.scrollTop,formPosition:form.scrollTop,detail:counts.some(c=>c!==1)?[p.top,intervals,borders.filter(path=>Math.abs(path.getBoundingClientRect().top-p.top)<2&&path.getBoundingClientRect().width>100).map(path=>[path.getAttribute("d"),path.getBoundingClientRect().top,path.parentNode.parentNode.className,path.getAttribute("stroke-width")])]:undefined,minSeams:Math.min(...counts),maxSeams:Math.max(...counts),formOverflow:form.scrollWidth-form.clientWidth,formScroll:form.scrollHeight>form.clientHeight,formEdges:form.querySelectorAll("svg[data-shared-border-overlay] path[d]").length,formGaps:seams,barBottom:Math.round(form.getBoundingClientRect().bottom-bar.getBoundingClientRect().bottom),gap:p.top===l.top?p.left-l.right:p.top-l.bottom,stacked:p.top!==l.top,overflow:pane.scrollWidth-pane.clientWidth,scroll:pane.scrollHeight>pane.clientHeight,touch:Math.min(...buttons.map(b=>b.offsetHeight)),paths:document.querySelectorAll("svg[data-shared-border-overlay] path[d]").length};
   },scroll);
   if(result.detail)console.log(width,deviceScaleFactor,hasTouch,scroll,result.bodyOverflow,result.titleWidth,result.minSeams,result.maxSeams,result.barBottom,result.gap);
   if(result.detail)console.log(JSON.stringify(result.detail));
   assert(result.formEdges>0&&result.formScroll&&result.formOverflow<=1&&result.formGaps.every(g=>Math.abs(g)<0.1)&&result.barBottom===0);
   assert.equal(result.minSeams,1);
   assert.equal(result.maxSeams,1);
   assert(result.bodyOverflow<=1&&result.titleWidth>=cases.minTouch);
   assert.equal(result.position,scroll);
   assert.equal(result.formPosition,scroll);
   assert.equal(result.stacked,width<=544);
   assert.equal(result.gap,cases.gap);
   assert(result.paths>0&&result.scroll&&result.overflow<=1);
   if(hasTouch)assert(result.touch>=cases.minTouch);
   }
  }
  const toggle=page.getByRole("button",{name:"Text0",exact:true});
  await toggle.press("Enter");
  assert.equal(await toggle.getAttribute("aria-expanded"),"false");
  await toggle.press("Space");
  assert.equal(await toggle.getAttribute("aria-expanded"),"true");
  console.log("Passed",cases.widths.length*2,"width and scroll cases",deviceScaleFactor,hasTouch);
  await page.close();
 }
 }finally{await browser.close()}
}
run().catch(e=>{console.error(e);process.exitCode=1});
