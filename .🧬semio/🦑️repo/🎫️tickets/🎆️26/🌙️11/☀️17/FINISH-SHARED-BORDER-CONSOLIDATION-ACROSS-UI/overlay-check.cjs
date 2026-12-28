Object.assign(process.env,{"ui": "🧰️framework/🔨️modules/🖱️ui", "sb": "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx", "map": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost", "ma": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🎛️map-actions/🟦️.tsx", "graph": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph", "an": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🗒️annotations/🖱️layer/🟦️.tsx", "me": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🛠️map-editing/🟦️.tsx", "overlay": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/overlay-layout.json"});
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
const rows=load(process.env.sb,{"../🌈️Surface/🟦️.tsx":{SurfaceScope:({children})=>children,useLevel:()=>"base",surfaceFillClass:()=>"glass"},"../../🔨️modules/🏷️class-name-composition/🟦️.ts":load(process.env.ui+"/🔨️modules/🏷️class-name-composition/🟦️.ts",{}),"../🗂️WindowChrome/shared-border.ts":{useSharedBorderFrameRef:ref=>node=>{if(ref)ref.current=node}}});
const {graph,map,an,ma,overlay}=process.env;
const read=p=>JSON.parse(fs.readFileSync(p,"utf8"));
const rule=read(overlay),fx=read(graph+"/🗒️annotations/🧫️fixtures/🔣️.json");
const annotations=load(graph+"/🗒️annotations/🟦️.ts",{});
const labels=read(graph+"/🗒️annotations/🗣️labels/🔣️.json");
const h=React.createElement;
const ports={"../../../⌨️editor-input/🟦️.ts":load("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts",{}),"@semio-tech/ui-react":{...rows,useLabel:id=>id?.split(".").pop(),Surface:"div"},"../../../⚛️react-port/🟦️.ts":React,"../🟦️.ts":annotations,"../../🧩️extension-texts/🟦️.ts":{catalogueText:(text,language)=>text[language]},"../🗣️labels/🔣️.json":{default:labels}};
const {AnnotationLayer}=load(an,ports);
const edits=[];
const layers=render(h(React.Fragment,null,...rule.locales.map(language=>h(AnnotationLayer,{key:language,language,capabilitiesJson:JSON.stringify({engine:"flow",annotations:fx.annotations}),nodes:fx.nodes,selection:[],camera:{x:0,y:0,zoom:1},size:fx.size,editable:true,request:null,onRequested:()=>{},onEdit:ops=>edits.push(ops)}))));
const graphs=Array.from(layers.container.querySelectorAll("[data-graph-annotations]"));
const entries=graphs.map(g=>g.querySelector("[data-annotation-entry]"));
assert.equal(new Set(entries.map(btn=>btn.getAttribute("aria-describedby"))).size,rule.annotation.entries);
const samples=[];
for(const [index,entry] of entries.entries()){
 const root=graphs[index];
 assert(root.contains(document.getElementById(entry.getAttribute("aria-describedby"))));
 entry.focus();fireEvent.keyDown(entry,{key:"Enter"});
 const form=root.querySelector("form");
 assert(form.hasAttribute(rule.frame));
 assert.equal(form.querySelectorAll("[data-shared-border-cell] input[type=radio]").length,rule.annotation.colors);
 assert.equal(form.querySelectorAll("button[data-shared-border-cell]").length,rule.annotation.actions);
 samples.push(form.outerHTML);
 fireEvent.keyDown(form.querySelector("textarea"),{key:rule.annotation.returnKey});
 assert.equal(document.activeElement,entry);
 assert.equal(edits.length,0);
}
fireEvent.click(entries[1]);
fireEvent.change(graphs[1].querySelector("textarea"),{target:{value:"Eingaben"}});
fireEvent.click(graphs[1].querySelector("input[aria-label='Grün']"));
fireEvent.submit(graphs[1].querySelector("form"));
assert.deepEqual(edits[0].map(x=>x.value),["Eingaben","green"]);
layers.unmount();
console.log("Passed distinct annotation help, local focus return, cancel, text and color editing");
const input=load(map+"/🫵️map-input/🟦️.ts",{});
ports["../🫵️map-input/🟦️.ts"]=input;
const {MapActionBar,MapOverlayColumn}=load(ma,ports);
const runs=[];
const actions=rule.map.actions.map((id,index)=>({id,disabled:index===1,run:k=>runs.push([id,k])}));
const bar=render(h(MapActionBar,{actions,coarse:true}));
const group=bar.container.querySelector("[data-map-actions]");
assert(group.hasAttribute(rule.frame)&&group.hasAttribute("data-shared-border-wrap"));
for(const b of group.querySelectorAll("button")){
 assert(b.hasAttribute(rule.cell));fireEvent.click(b,{detail:b.dataset.mapAction==="finishDraft"?0:1});
}
assert.deepEqual(runs,[["finishDraft",true],["cancelDraft",false]]);
samples.push(group.outerHTML);
bar.unmount();
console.log("Passed coarse map bar cells and disabled, keyboard and pointer actions");
const mapSource=fs.readFileSync(process.env.me,"utf8");
const panelCode=mapSource.slice(mapSource.indexOf("const LEGEND_SWATCHES"),mapSource.indexOf("function hidden"))+
 mapSource.slice(mapSource.indexOf("function LayerMove"),mapSource.indexOf("type MapEditingProps"))+
 mapSource.slice(mapSource.indexOf("function MapLayerPanel"))+
 'export function TestOverlay({legend,dispatch}){ const overlayIndex={reorderable:true},tool="measure",path=[1,2],lengthLabel="Länge 10,34 km",running={area:true},areaLabel="Fläche 12,34 km²",hovered=true,scale={widthPx:90,text:"100 m"},scaleLabel="Scale",pointerLabel="Location",formatCoordinate=()=>"51.5678°, 27.1234°",language="de",coarse=true; return ('+
 mapSource.slice(mapSource.indexOf('<MapOverlayColumn side="start">'),mapSource.indexOf('    </>\n  );\n}, sameEditingInputs'))+');}';
const jsx=(source,env)=>{
 const code=ts.transpileModule(source,{fileName:"test.tsx",compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText;
 const exports={};
 Function("require","exports",...Object.keys(env),code)(require,exports,...Object.values(env));
 return exports;
};
const {TestOverlay}=jsx(panelCode,{...ports["@semio-tech/ui-react"],...input,MapOverlayColumn,MapActionBar,actions,useEffect:React.useEffect,useRef:React.useRef});
const legend=[{id:'a"b',geometry:"point"},{id:"regions",geometry:"area"},{id:"Fahrradverkehrsverbindungen",geometry:"line"}];
const moves=[];
const dispatch=(verb,args)=>moves.push([verb,args]);
const mapView=render(h(TestOverlay,{legend,dispatch}));
const stack=mapView.container.querySelector("[data-map-overlays]");
assert(stack.hasAttribute(rule.frame));
assert(stack.querySelector("[data-map-measure]"));
const details=stack.querySelector("details");
assert.equal(details.open,rule.map.legendExpanded);
fireEvent.click(details.querySelector("summary"));
assert(!details.open);
assert(stack.querySelector("[data-map-measure]"));
fireEvent.click(details.querySelector("summary"));
fireEvent.click(stack.querySelector("[data-map-layer-move=up]"));
assert.equal(moves.length,0);
fireEvent.click(stack.querySelector("[data-map-layer-move=down]"));
assert.deepEqual(moves,[["moveLayer",{layerId:'a"b',direction:"down"}]]);
mapView.rerender(h(TestOverlay,{legend:[legend[1],legend[0],legend[2]],dispatch}));
assert.equal(document.activeElement.dataset.mapLayer,'a"b');
const mapMarkup=mapView.container.innerHTML;
mapView.unmount();
console.log("Passed map legend folding, live measurement, layer boundaries and reordered focus");
async function checkBrowser(){
 const {chromium}=require("playwright");
 const {compile}=require("tailwindcss");
 const compiler=await compile("@theme { --spacing: 0.25rem; --spacing-single: 0.25rem; --text-xs: 0.75rem; --font-weight-semibold: 600; } @tailwind utilities;");
 const sharedCss=fs.readFileSync(process.env.ui+"/🎨️styling/🖌️ui/🎨️.css","utf8");
 const rowCss=sharedCss.match(/\[data-shared-border-cells\] \{\s*gap: 0;\s*\}/)[0]+sharedCss.match(/\[data-shared-border-wrap\] > :is\([^{}]+\) \{\s*flex: 1 0 auto;\s*\}/)[0];
 const browser=await chromium.launch({executablePath:chromium.executablePath(),headless:true,args:["--disable-gpu"]});
 try {
  for(const hasTouch of [false,true]){
  const page=await browser.newPage({hasTouch});
  for(const size of rule.sizes) {
   const markup=rule.locales.map(language=>{
    const v=render(h(AnnotationLayer,{language,capabilitiesJson:JSON.stringify({engine:"flow",annotations:fx.annotations}),nodes:fx.nodes,selection:[],camera:{x:0,y:0,zoom:1},size:{w:size.width,h:size.height},editable:true,request:null,onRequested:()=>{},onEdit:()=>{}}));
    fireEvent.click(v.container.querySelector("[data-annotation-entry]"));
    const html=v.container.querySelector("form").outerHTML;
    v.unmount();return html;
   });
   const html=[mapMarkup.replace("width: 90px","width: "+Math.min(90,Math.floor(size.width/2)-12)+"px")+rightMarkup,...markup].map(body=>'<article style="position:relative;width:'+size.width+'px;height:'+size.height+'px">'+body+'</article>').join("");
   const raw=[...html.matchAll(/class="([^"]*)"/g)].flatMap(m=>m[1].replaceAll("&amp;","&").split(/\s+/));
   const css=fs.readFileSync(require.resolve("tailwindcss/preflight.css"),"utf8")+compiler.build([...new Set(raw)])+rowCss;
   await page.setContent("<style>"+css+"</style>"+html);
   const report=await page.evaluate(()=>{
    const rect=node=>node.getBoundingClientRect();
    const outside=[...document.querySelectorAll("article")].map(container=>[container.scrollWidth-container.clientWidth,container.scrollHeight-container.clientHeight]);
    const overflow=[...document.querySelectorAll("[data-shared-border-frame], [data-shared-border-wrap], [data-map-readout]")].filter(n=>n.scrollWidth>n.clientWidth+1).map(n=>n.outerHTML.slice(0,105));
    const gaps=[];
    for(const group of document.querySelectorAll("[data-shared-border-wrap]")){
     const cells=[...group.querySelectorAll(":scope > [data-shared-border-cell]")];
     for(let i=1;i<cells.length;i++){
      const a=rect(cells[i-1]),b=rect(cells[i]);
      const distance=Math.round(b.top===a.top?b.left-a.right:b.top-a.bottom);
      gaps.push(distance===0?0:[distance,group.outerHTML.slice(0,200),cells[i-1].outerHTML.slice(0,140),cells[i].outerHTML.slice(0,140),a.toJSON(),b.toJSON()]);
     }
    }
    const bar=document.querySelector("[data-map-actions]");
    const top=rect(document.querySelector("[data-map-overlays]"));
    const readout=document.querySelector("[data-map-readout]");
    const finder=document.querySelector("[data-map-place-finder]");
    const credit=document.querySelector("[data-map-credits]");
    const right=rect(finder).left;
    const cross=top.right>right+0.5||rect(bar).right>right+0.5||rect(readout).right>right+0.5||rect(finder).bottom>rect(credit).top+0.5;
    return {outside,overflow,barHeight:rect(bar).height,readoutHeight:rect(readout).height,gaps:[...new Set(gaps)],overlap:cross||top.bottom>rect(readout).top+0.5||rect(readout).bottom>rect(bar).top+0.5,touch:Math.min(...[...bar.children].map(c=>rect(c).height)),clipped:readout.scrollHeight>readout.clientHeight+1};
   });
   console.log(size.width,hasTouch,JSON.stringify(report));
   assert(report.outside.every(([x,y])=>x===0&&y===0));
   assert.deepEqual(report.overflow,[]);
   assert.deepEqual(report.gaps,[rule.gap]);
   assert(!report.overlap&&!report.clipped);
   assert(report.touch>=rule.map.touchMinimum && report.barHeight>=rule.map.touchMinimum);
  }
  await page.close();
  }
 }finally{await browser.close()}
}

ports["../../⚛️react-port/🟦️.ts"]=React;
ports["../🔎️place-search/🟦️.ts"]=load(map+"/🔎️place-search/🟦️.ts",{});
const {MapPlaceFinder}=load(map+"/🔍️place-finder/🟦️.tsx",ports);
const {MapAttribution}=load(map+"/🧾️map-attribution/🟦️.tsx",ports);
const searchProps={places:Array.from({length:8},(_,i)=>({id:String(i),captions:["Zürich "+i],kind:"position"})),onPick:place=>assert.equal(place.id,"1")};
const finder=render(h(MapPlaceFinder,searchProps));
const box=finder.getByRole("combobox");
fireEvent.change(box,{target:{value:"zurich"}});
const list=finder.getByRole("listbox");
assert(list.classList.contains(rule.scroll));
Object.defineProperty(list,"clientHeight",{value:24});
Object.defineProperties(list.children[1],{offsetTop:{value:24},offsetHeight:{value:24}});
fireEvent.keyDown(box,{key:"ArrowDown"});
assert.equal(list.scrollTop,24);
const searchMarkup=finder.container.innerHTML;
fireEvent.keyDown(box,{key:"Enter"});
assert.equal(box.getAttribute("aria-expanded"),"false");
fireEvent.change(box,{target:{value:"nonexistent-location"}});
assert(finder.getByRole("status").hasAttribute(rule.cell));
assert(box.closest("[data-map-place-finder]").classList.contains(rule.scroll));
finder.unmount();
const credits=render(h(MapAttribution,{renderMode:"hybrid"}));
assert.equal(credits.container.querySelectorAll("a["+rule.cell+"]").length,4);
const creditMarkup=credits.container.innerHTML;
credits.unmount();
console.log("Passed scroll-to-option, keyboard selection and map credit cells");
ports["@semio-tech/ui-react"].Button=({text,onClick})=>h("button",{"data-shared-border-cell":"",onClick},text);
const {MapTileNotice}=load(map+"/🚦️tile-notice/🟦️.tsx",ports);
let retries=0;
const noticeProps={status:{done:1,total:4,failed:1},onRetry:()=>retries++};
const notice=render(h(MapTileNotice,noticeProps));
const progress=notice.getByRole("progressbar");
assert.deepEqual(["min","max","now"].map(k=>progress.getAttribute("aria-value"+k)),["0","4","1"]);
assert(notice.getByRole("status"));
fireEvent.click(notice.getByRole("button"));
assert.equal(retries,1);
notice.rerender(h(MapTileNotice,{...noticeProps,status:{done:4,total:4,failed:0}}));
assert.equal(notice.container.childElementCount,0);
notice.unmount();
console.log("Passed tile progress, retry and completion");
const right=render(h(MapOverlayColumn,{side:"end"},h(MapTileNotice,noticeProps),h(MapPlaceFinder,searchProps),h(MapAttribution,{renderMode:"hybrid"})));
fireEvent.change(right.getByRole("combobox"),{target:{value:"zurich"}});
const rightMarkup=right.container.innerHTML;
right.unmount();
if(process.argv.includes("--browser"))checkBrowser().catch(error=>{console.error(error);process.exitCode=1});
