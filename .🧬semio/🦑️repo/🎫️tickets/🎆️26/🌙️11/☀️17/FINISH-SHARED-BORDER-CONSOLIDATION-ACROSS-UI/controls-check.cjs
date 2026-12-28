Object.assign(process.env,{"sb": "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx", "med": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎬️MediaTransportHost/🟦️.tsx", "ic": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🟦️.tsx", "ie": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🪟️ink-overlays/🟦️.tsx", "kit": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🎬️media/🟦️.ts", "controlCase": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️editor-controls/controls.json", "mediaFixture": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎬️MediaTransportHost/🧪️tests/🧫️fixtures/♻️lifecycle/🔣️.json", "coll": "🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🤝️collaboration/🟦️.ts", "inkOps": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🌳️ink-document-ops/🟦️.ts", "statusHost": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⏳️HostActivity/🟦️.tsx", "mtp": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎬️MediaTransportHost/🧪️tests/♻️lifecycle/🟦️.tsx", "ui": "🧰️framework/🔨️modules/🖱️ui"});
const fs=require("node:fs"),ts=require("typescript"),assert=require("node:assert/strict"),path=require("node:path");
const dom=new (require("jsdom").JSDOM)("<!doctype html><body></body>",{pretendToBeVisual:true});
for(const key of ["window","document","Node","Element","HTMLElement","MutationObserver","getComputedStyle","KeyboardEvent","requestAnimationFrame","cancelAnimationFrame"])globalThis[key]=dom.window[key];
const React=require("react"),{render,fireEvent,act,within}=require("@testing-library/react");
function load(file,ports,source=fs.readFileSync(file,"utf8")){
 const code=ts.transpileModule(source,{fileName:file,compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText;
 const exports={};
 Function("require","exports",code)(id=>ports[id]??require(id),exports);
 return exports;
}
const rows=load(process.env.sb,{"../🌈️Surface/🟦️.tsx":{SurfaceScope:({children})=>children,useLevel:()=>"base",surfaceLevelAbove:()=>"chip",surfaceFillClass:()=>"glass"},"../../🔨️modules/🏷️class-name-composition/🟦️.ts":load(process.env.ui+"/🔨️modules/🏷️class-name-composition/🟦️.ts",{}),"../🗂️WindowChrome/shared-border.ts":{useSharedBorderFrameRef:ref=>node=>{if(ref)ref.current=node}}});
const {med,ic,ie,kit,controlCase,mediaFixture,coll,inkOps,statusHost,mtp,ui}=process.env;
const cases=JSON.parse(fs.readFileSync(controlCase));
const h=React.createElement;
const labels=load(coll,{});
const activity="../⏳️HostActivity/🟦️.tsx";
const uiPort={...rows,sharedBorderlessBoxProps:{},Surface:({children})=>children,Input:React.forwardRef((props,ref)=>h("input",{...props,ref})),useLabel:id=>labels.collaborationEn.ink[id.split(".").pop()]?.label.normal??id.split(".").pop(),IconShotFrame:({children})=>children};
const ports={"@semio-tech/ui-react":uiPort,"../../⚛️react-port/🟦️.ts":React,"../⚛️react-port/🟦️.ts":React};
if(fs.existsSync(statusHost))ports[activity]=load(statusHost,ports);
const ops=load(inkOps,{"../../✏️TextEditor/🖍️buffer-and-edit-helpers/🟦️.tsx":{},"../📐️ink-geometry/🟦️.ts":{}});
const ink=load(ie,{...ports,"../🌳️ink-document-ops/🟦️.ts":ops});
const errors=[];
const checks=async(name,fn)=>{try{await fn();console.log("Passed",name)}catch(e){errors.push(name);console.error(name,String(e).slice(0,170))}finally{require("@testing-library/react").cleanup()}};
const markup=[];
(async()=>{
const block={id:"note",name:"Note",columns:["A"],rows:[[{content:"one"}]],paragraphs:[{runs:[{text:"Title"}]}]};
let commits=0,cancels=0;
const props={block,screenBounds:cases.bounds,onCommit:()=>commits++,onCancel:()=>cancels++};
await checks("ink focus and keyboard formatting",()=>{
 const view=render(h(ink.InkTextEditorOverlay,props));
 const editor=view.container.querySelector("[contenteditable]");
 const btn=view.getAllByRole("button")[0];
 btn.focus();assert.equal(commits,0);
 const commands=[];
 document.execCommand=(id)=>commands.push([id,window.getSelection().toString()]);
 fireEvent.click(btn);assert.deepEqual(commands,[["bold","Title"]]);
 assert.equal(document.activeElement,editor);
 for(const row of cases.format)assert(view.getByRole("button",{name:row.en}));
 markup.push(view.container.innerHTML);
 btn.focus();fireEvent.keyDown(btn,{key:"Escape"});btn.blur();assert.deepEqual([commits,cancels],[0,1]);
});
for(const f of cases.finish)await checks("table "+f.key,()=>{
 const item=key=>h(ink.InkTableCellEditorOverlay,{...props,row:0,col:0,key});
 const view=render(h(React.Fragment,null,item(1),item(2)));
 const [first,second]=view.container.querySelectorAll("input");
 commits=cancels=0;fireEvent.keyDown(second,{key:f.key});fireEvent.blur(second);
 assert.deepEqual([commits,cancels],[f.commit,f.cancel]);assert.notEqual(first.id,second.id);
});
await checks("inline link entry and return",()=>{
 commits=cancels=0;
 const view=render(h(ink.InkTextEditorOverlay,props));
 const editor=view.container.querySelector("[contenteditable]");
 const link=view.getByRole("button",{name:"Link"});
 const commands=[];
 document.execCommand=(id,_,url)=>commands.push([id,url,window.getSelection().toString()]);
 link.focus();fireEvent.click(link);
 fireEvent.keyDown(view.getByLabelText("Link URL"),{key:"Escape"});
 assert.equal(document.activeElement,editor);
 assert.deepEqual([commits,cancels],[0,0]);
 link.focus();fireEvent.click(link);
 const url=view.getByLabelText("Link URL");
 fireEvent.change(url,{target:{value:"https://example.org/"}});fireEvent.keyDown(url,{key:"Enter"});
 assert.deepEqual(commands,[["createLink","https://example.org/","Title"]]);
 editor.blur();assert.deepEqual([commits,cancels],[1,0]);
});
const kitModule=load(kit,{});
const fixture=JSON.parse(fs.readFileSync(mediaFixture));
const builder=fs.readFileSync(mtp,"utf8");
const valueFn=builder.slice(builder.indexOf("  const props ="),builder.indexOf("  /**",builder.indexOf("  const props =")));
const value=new Function("fixture","mediaTransportLabels",ts.transpileModule(valueFn,{compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText+"\nreturn props()")(fixture,kitModule.mediaTransportLabels);
const owner={...fixture.identity,port:{}};
const runs=[];
const {MediaTransportHost}=load(med,{...ports,"@semio-tech/plugin-window-kits/media":kitModule,"./🔗️owner-scope/🟦️.tsx":{useMediaTransportOwner:()=>owner},"@semio-tech/framework-os/modules/renderer/engine/media/lifecycle":{collectMediaTransportBytes:args=>new Promise(resolve=>runs.push({resolve,args}))}});
const host=()=>h(MediaTransportHost,{value,nodeId:7,nodeKey:"media.transport"});
const ready=()=>act(async()=>runs.at(-1).resolve({mediaType:value.mediaType,chunks:[Uint8Array.of(0)]}));
const proto=window.HTMLMediaElement.prototype;
proto.pause=proto.load=()=>{};
await checks("media ownership, stale playback and key isolation",async()=>{
 let leaked=0,fail;
 proto.play=()=>new Promise((_,reject)=>{fail=reject});
 const root=()=>h("div",{onKeyDown:()=>leaked++},host());
 const view=render(root());
 await ready();
 const panel=view.container.querySelector('[data-media-state="ready"]');
 fireEvent.change(view.getAllByRole("slider")[1],{target:{value:"150"}});
 fireEvent.keyDown(panel,{key:" ",isComposing:true});
 assert.equal(fail,undefined);leaked=0;
 fireEvent.keyDown(panel,{key:" "});
 owner.windowId=cases.transport.owner;view.rerender(root());await ready();
 const start=view.getAllByRole("slider")[1].value;
 await act(async()=>fail(new Error("prior playback")));
 assert.deepEqual([start,leaked,!!view.container.querySelector('[data-media-state="ready"]')],["100",0,true]);
});
await checks("media shared transport",async()=>{
 const view=render(host());
 assert(view.getByRole("progressbar").closest("[data-shared-border-frame]"));
 await ready();
 assert.equal(view.getAllByRole("slider").length,cases.transport.sliders);
 for(const slider of view.getAllByRole("slider"))assert(slider.closest("[data-shared-border-cell]"));
 markup.push(view.container.innerHTML);
});
await checks("icon progress cancel retry",async()=>{
 const pending=[];
 const {IconRenderHost}=load(ic,{...ports,"./🚚️request/🟦️.ts":{renderIconRequest:(request,signal,update)=>new Promise(resolve=>pending.push({signal,update,resolve}))}});
 const view=render(h(IconRenderHost,{node:{surfaceId:"a",iconRender:{requestJson:'{"width":128,"height":128}'}}}));
 assert(view.getByRole("progressbar").closest("[data-shared-border-frame]"));
 await act(async()=>new Promise(resolve=>requestAnimationFrame(resolve)));
 act(()=>pending[0].update(2,7));
 assert.equal(view.getByRole("progressbar").value,2);
 fireEvent.click(view.getByRole("button",{name:"cancel"}));
 assert(pending[0].signal.aborted);
 fireEvent.click(view.getByRole("button",{name:"retry"}));
 await act(async()=>new Promise(resolve=>requestAnimationFrame(resolve)));
 await act(async()=>pending[0].resolve({dataUrl:"stale"}));
 assert(!view.queryByRole("img"));
 await act(async()=>pending[1].resolve({dataUrl:"fresh"}));
 assert.equal(view.getByRole("img").getAttribute("src"),"fresh");
});
if(process.argv.includes("--browser"))await browserChecks();
if(errors.length)process.exitCode=1;})().catch(error=>{console.error(error);process.exitCode=1});
async function browserChecks(){
 const {chromium}=require("playwright");
 const {compile}=require("tailwindcss");
 const compiler=await compile("@theme { --spacing: 0.25rem; --spacing-single: 0.25rem; --text-xs: 0.75rem; --text-sm: 0.875rem; --font-weight-bold: 700; } @tailwind utilities;");
 const sharedCss=fs.readFileSync(ui+"/🎨️styling/🖌️ui/🎨️.css","utf8");
 const rules=require("postcss").parse(sharedCss).nodes.filter(rule=>rule.type==="rule"&&(rule.selector==="[data-shared-border-cells]"||rule.selector.startsWith("[data-shared-border-wrap]")));
 assert(rules.some(rule=>rule.selector.includes("[data-shared-border-cell]")));
 const rowCss=rules.join("\n");
 const modules={};
 for(const [id,file] of Object.entries({"react":"react","react/jsx-runtime":"react-jsx-runtime","scheduler":"scheduler","react-dom":"react-dom","react-dom/client":"react-dom-client"})){
   const pkg=file.startsWith("react-dom")?"react-dom":id.split("/")[0];
   modules[id]=fs.readFileSync(path.join(path.dirname(require.resolve(pkg)),"cjs",file+".production.js"),"utf8");
 }
 for(const [id,file] of Object.entries({"ink":ie,"../🌳️ink-document-ops/🟦️.ts":inkOps,"rows":process.env.sb,"../../🔨️modules/🏷️class-name-composition/🟦️.ts":ui+"/🔨️modules/🏷️class-name-composition/🟦️.ts"})){
   modules[id]=ts.transpileModule(fs.readFileSync(file,"utf8"),{fileName:file,compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText;
 }
 const browser=await chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 try{
 for(const hasTouch of [false,true]){
 const page=await browser.newPage({hasTouch});
 page.setDefaultTimeout(2500);
 page.on("pageerror",error=>console.error(error.message));
 const html='<main style="position:relative;width:156px;height:120px"></main><button id="outside">Outside</button><article style="width:156px">'+markup.at(-1)+'</article>';
 await page.setContent(html);
 await page.evaluate(({modules,cases,locale})=>{
   const cache={"../../✏️TextEditor/🖍️buffer-and-edit-helpers/🟦️.tsx":{},"../📐️ink-geometry/🟦️.ts":{},"../🌈️Surface/🟦️.tsx":{SurfaceScope:({children})=>children,useLevel:()=>"base",surfaceLevelAbove:()=>"chip",surfaceFillClass:()=>"glass"},"../🗂️WindowChrome/shared-border.ts":{useSharedBorderFrameRef:ref=>node=>{if(ref)ref.current=node}}};
   function get(id){
    if(cache[id])return cache[id];
    if(!modules[id])throw Error(id);
    const m={exports:{}};
    Function("require","module","exports",modules[id])(get,m,m.exports);
    return cache[id]=m.exports;
   }
   const react=get("react");
   cache["../../⚛️react-port/🟦️.ts"]=react;
   cache["@semio-tech/ui-react"]={...get("rows"),useLabel:id=>locale[id.split(".").pop()]?.label.normal??id};
   window.results=[];
   get("react-dom/client").createRoot(document.querySelector("main")).render(react.createElement(get("ink").InkTextEditorOverlay,{block:{paragraphs:[{runs:[{text:"Title"}]}]},screenBounds:cases.bounds,onCommit:p=>window.results.push(p),onCancel:()=>window.results.push("cancel")}));
 },{modules,cases,locale:(hasTouch?labels.collaborationDe:labels.collaborationEn).ink});
 await page.waitForFunction(()=>document.activeElement?.isContentEditable);
 const raw=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));
 const css=fs.readFileSync(require.resolve("tailwindcss/preflight.css"),"utf8")+compiler.build([...new Set(raw)])+rowCss;
 await page.addStyleTag({content:css});
 const geometry=await page.evaluate(()=>{
  const rect=n=>n.getBoundingClientRect();
  const gaps=[];
  for(const row of document.querySelectorAll("[data-shared-border-wrap]")){
   const cells=[...row.children].map(rect);
   for(let i=1;i<cells.length;i++){
    const a=cells[i-1],b=cells[i];
    gaps.push(Math.round(b.top===a.top?b.left-a.right:b.top-a.bottom));
   }
  }
  return {overflow:[...document.querySelectorAll("main,article,[data-shared-border-cells]")].map(e=>e.scrollWidth-e.clientWidth),gaps,touch:Math.min(...[...document.querySelectorAll("main button, article button, article input")].map(n=>rect(n).height))};
 });
 console.log(hasTouch,geometry);
 assert(geometry.overflow.every(n=>n<=1)&&geometry.gaps.every(n=>n===0));
 if(hasTouch)assert(geometry.touch>=cases.transport.minimumTouchHeight);
 for(let i=0;i<4;i++)await page.keyboard.press("Shift+Tab");
 assert.equal(await page.evaluate(()=>document.activeElement.getAttribute("aria-label")),cases.format[0][hasTouch?"de":"en"]);
 await page.keyboard.press("Enter");
 assert(await page.evaluate(()=>document.activeElement.isContentEditable));
 await page.locator("#outside").click();
 const saved=await page.evaluate(()=>window.results);
 assert.deepEqual(saved,[[{runs:[{text:"Title",bold:true}]}]]);
 console.log("Passed live keyboard formatting",hasTouch);
 await page.close();
 }
 }finally{await browser.close()}
}
