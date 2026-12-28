const path=require("node:path"),fs=require("node:fs"),ts=require("typescript"),assert=require("node:assert/strict");
const [menu,theme,fixture]=["🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx", "🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/areas.json"];
const modules={},read=p=>fs.readFileSync(p,"utf8");
for(const [id,file] of Object.entries({"react":"react","react/jsx-runtime":"react-jsx-runtime","scheduler":"scheduler","react-dom":"react-dom","react-dom/client":"react-dom-client"})){
 const pkg=file.startsWith("react-dom")?"react-dom":id.split("/")[0];
 modules[id]=read(path.join(path.dirname(require.resolve(pkg)),"cjs",file+".production.js"));
}
function include(file){
 if(file in modules)return file;
 if(file.startsWith("@"))return file;
 const id=path.basename(path.dirname(file));
 if(["⌨️control-hotkey-presentation","🪆️slot","👻️PanelGhost","📏️row-alignment","🎗️UiLabel","⚛️react","🔣️Icons","🌈️Surface","🏷️Label","🐚️ShellScope","🧭️flow-direction-context","🔘️trigger"].includes(id))return id;
 if(!fs.existsSync(file))throw Error(file);
 if(file.endsWith(".json")){modules[file]="module.exports={default:"+read(file)+"}";return file}
 if(!file.match(/\.tsx?$/))throw Error(file);
 modules[file]="";
 const code=ts.transpileModule(read(file),{fileName:file,compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText;
 modules[file]=code.replace(/require\("([^"]+)"\)/g,(_,raw)=>{const name=JSON.parse('"'+raw+'"');return "require("+JSON.stringify(include(name.startsWith(".")?path.resolve(path.dirname(file),name):name))+")"});
 return file;
}
const entry=include(path.resolve(menu));
modules.button="module.exports=require("+JSON.stringify(include(path.resolve("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔘️Button/🟦️.tsx")))+")";
for(const [id,file] of Object.entries({"mapUI": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗺️navigator/🟦️.tsx", "filterUI": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/👁️colour-vision/🟦️.tsx", "mapCore": "🧰️framework/🔨️modules/🖼️canvas/📷️camera/🗺️navigator/🟦️.ts", "turn": "🧰️framework/🔨️modules/🖼️canvas/📷️camera/🔄️rotation/🟦️.ts", "filterCore": "🧰️framework/🔨️modules/🖱️ui/🧬️contract/🎨️colour/👁️vision/🟦️.ts", "meta": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧾️meta/🟦️.ts", "camera": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📷️camera-math/🟦️.ts","admin":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛂️SpaceAdministration/🟦️.tsx","library": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🟦️.tsx", "feed": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📡️EventFeedHost/🟦️.tsx"})){
 modules[id]=ts.transpileModule(read(file),{fileName:file,compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText;
}
const [canvasHost,paintHost,textHost,diagCases]=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🧪️tests/🧫️fixtures/🪟️diagnostics/🔣️.json"];
const frameClasses=[canvasHost,paintHost,textHost].map(p=>read(p).match(/"(semio-(?:canvas-2d-host|paint-2d-canvas-surface|text-editor-host) [^"]+)"/)[1]);
const editorTree=ts.createSourceFile(textHost,read(textHost),ts.ScriptTarget.Latest);
const diagnostics=editorTree.statements.find(n=>n.name?.text==="EditorDiagnostics");
if(diagnostics)modules.diag=ts.transpileModule("export "+diagnostics.getText(editorTree),{fileName:textHost,compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText;
async function main(){
 const compiler=await require("@tailwindcss/node").compile(read(theme),{base:path.dirname(path.resolve(theme)),onDependency:()=>{}});
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 const failures=[];
 try{
 for(const hasTouch of [false,true])for(const row of JSON.parse(read(fixture)).layouts){
  const {width,height}=row;Object.assign(row,JSON.parse(read(fixture)));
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

   const library={subscribe:()=>()=>{},thumbnail:async()=>null,list:async o=>Array.from({length:o?.deleted?1:row.entries},(_,i)=>({id:String(i),name:i?"Entry "+i:"L".repeat(90),changedAt:1700000000000}))};
   window.actions=[];
   const ui={...get(entry),cn:(...xs)=>xs.filter(Boolean).join(" "),sharedBorderlessBoxProps:{"data-shared-border-frame":"","data-shared-border-edges":""},Icon:()=>h("svg",{width:14,height:14}),useLabel:key=>key,ContextMenuController:()=>null};
   Object.assign(cache,{"../⚛️react-port/🟦️.ts":react,"@semio-tech/ui-react":ui,"../🏛️ShellHost/📣️replay-refusal/🟦️.ts":{localizedLabelTextV1:(labels,locale)=>labels[locale]},
   "./🧬️schema/🔣️.json":{default:row.schema},"../../../../🏪️store/🌐️browser-store/🟦️.ts":{},"../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts":{},"../../../../🏪️store/🌐️browser-store/📄️files/🟦️.ts":{},
   "../🗣️Interpreter/🖱️surface-menu/🟦️.ts":{useShellContextMenuFallback:()=>null,useMapContextMenuSpecs:()=>null},"../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts":{parseSceneJsonField:JSON.parse,WindowInstanceIdContext:react.createContext("feed-pane")},"@semio-tech/ui-contract/presentation/host-temporal-format":{formatHostTemporalValueV1:()=>"12:00"}});
   ui.registerUiTranslationBundles=bundle=>key=>key.split(".").reduce((o,k)=>o[k],bundle[row.locale].translation).label.normal;
   cache["🔣️Icons"].renderControlIcon=()=>h("svg",{width:14,height:14});
   Object.assign(cache["🏷️Label"],{useControlLabels:(_,value)=>({inlineText:value,accessibleLabel:value}),useControlInlineText:(_,value)=>value,useControlAccessibleLabel:(_,value)=>value,useControlTooltipText:()=>undefined});
   cache["📏️row-alignment"]={PropertyValueColumnContext:react.createContext(false)};
   cache["⌨️control-hotkey-presentation"]={ControlHotkeyBadge:()=>null};
   cache["🪆️slot"]={Slot:()=>null};
   ui.Button=get("button").Button;
   const host=document.querySelector("main");host.style.height="100dvh";
   const root=get("react-dom/client").createRoot(host);
   window.drawDiagnostics=(area,n)=>{
    if(!modules.diag)return;
    Object.assign(window,{SharedBorderRow:ui.SharedBorderRow,SharedBorderRowCell:ui.SharedBorderRowCell,localizedLabelTextV1:(labels,locale)=>labels[locale]});
    get("react-dom/client").createRoot(area).render(h(get("diag").EditorDiagnostics,{diagnostics:Array.from({length:n},(_,i)=>({message:"W".repeat(90),severity:"warning",start:i,end:i+1}))}));
   };
   window.maps=()=>{
    const data=[{role:"meta",navigator:true,colourVision:{mode:"deutan"}}];
    cache["@semio-tech/framework"]={canvas2dLayerRecords:key=>key==="opaque"?data:[]};
    Object.assign(cache,{"../../⚛️react-port/🟦️.ts":react,"../🔄️rotation/🟦️.ts":get("turn"),"../🧾️meta/🟦️.ts":get("meta"),"../🧭️navigation/🟦️.ts":{canvasContentBoundsV1:()=>[0,0,180,80]},"@semio-tech/ui-contract/colour/vision":get("filterCore"),"../../🏛️ShellHost/📣️replay-refusal/🟦️.ts":{localizedLabelTextV1:(labels,locale)=>labels[locale]}});
    cache["../../../../../../../../🔨️modules/🖼️canvas/📷️camera/🗺️navigator/🟦️.ts"]=get("mapCore");
    const Filter=get("filterUI").CanvasColourVisionV1,MapUI=get("mapUI").CanvasNavigatorV1;
    window.cameras=[0,1].map(()=>get("camera").observedCameraRefV1({x:50,y:40,zoom:2}));
    root.render(h("div",{},...cameras.map((camera,i)=>h("div",{key:i,style:{height:"110px",position:"relative",containerType:"size"}},h(Filter,{surfaceId:"same",layersJson:"opaque"},h("canvas",{style:{width:"100%",height:"100%"}})),h(MapUI,{camera,layersJson:"opaque",viewport:{width:80,height:40},onMove:(x,y)=>camera.current={...camera.current,x,y}})))));
   };
   window.admin=()=>{
    const Pane=get("admin").SpaceAdministrationPane;
    window.intents=[];
    root.render(h("div",{style:{height:"100%",overflow:"auto"}},...row.admin.spaceIds.map(spaceId=>{
     const page={spaceId,access:"author",space:{id:spaceId,name:"Space",visibility:"private"},capabilities:{renameSpace:true,setVisibility:true,deleteSpace:true,createInvite:true,upsertMember:true,removeMember:true,revokeInvite:true},members:{rows:Array.from({length:row.admin.members},(_,i)=>({userId:"member"+i,displayName:"User".repeat(25),role:"spectator"}))},invites:{rows:Array.from({length:row.admin.invites},(_,i)=>({inviteId:"Invite".repeat(12)+i,role:"author"}))}};
     return h(Pane,{key:spaceId,spaceId,page,phase:"ready",onIntent:x=>intents.push(x)});
    })));
   };
   window.feed=()=>root.render(h(get("feed").EventFeedHost,{node:{controllerId:"a",surfaceId:"b",eventFeed:{activateAction:"show",entriesJson:JSON.stringify(Array.from({length:row.entries},(_,i)=>({id:String(i),title:"T".repeat(60),detail:"D".repeat(120)})))}},onAction:x=>actions.push(x.args.id)}));
   root.render(h(get("library").DocumentLibraryV1,{library,locale:row.locale,activeId:row.active,onClose:()=>{}}));
  },{modules,entry,row:{...row,admin:JSON.parse(read("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛂️SpaceAdministration/🧪️tests/🧫️fixtures/🪟️pane/🔣️.json")),schema:JSON.parse(read("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧬️schema/🔣️.json"))}});
  const test=(ok,key)=>{if(!ok)failures.push([width,hasTouch,key])};
  const css=async()=>{
   const raw=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));
   await page.addStyleTag({content:compiler.build([...new Set(raw)])});
   await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r()))));
  };
  const cell=id=>page.locator('[data-semio-focus="'+id+'"]');
  await cell("open:0").waitFor({timeout:2400});
  await css();
  const geometry=async(selector)=>page.evaluate(sel=>{
   const els=[...document.querySelectorAll(sel)],first=els[0],root=document.querySelector("main");
   return {frame:first.parentElement.hasAttribute("data-shared-border-cells"),cells:els.every(x=>x.hasAttribute("data-shared-border-cell")),overflow:[root,...root.querySelectorAll("section,ul,li,form,[data-shared-border-cells]")].some(x=>x.scrollWidth>x.clientWidth+1),joined:els.slice(1).every((x,i)=>Math.abs(x.getBoundingClientRect().top-els[i].getBoundingClientRect().bottom)<1),scroll:[...root.querySelectorAll("*")].some(x=>x.scrollHeight>x.clientHeight&&getComputedStyle(x).overflowY==="auto")};
  },selector);
  for(const [k,v] of Object.entries(await geometry("[data-semio-document-id]")))test(k==="overflow"?!v:v,"library "+k);
  for(const [start,key,end] of row.moves){await cell(start).press(key);test(await page.evaluate(()=>document.activeElement.dataset.semioFocus)===end,key+end)}
  await cell("open:0").press("F2");await css();
  test(!(await geometry("[data-semio-document-id]")).overflow,"rename overflow");
  await cell("name").press("Escape");
  test(await page.evaluate(()=>document.activeElement.dataset.semioFocus)==="rename:0","rename focus");
  await cell("trash").click();await cell("purge:0").click();await css();
  test(!(await geometry("[data-semio-deleted-id]")).overflow,"trash overflow");
  await cell("keep").press("Escape");
  test(await page.evaluate(()=>document.activeElement.dataset.semioFocus)==="purge:0","purge focus");
  await page.evaluate(()=>feed());
  const entries=page.locator(".semio-event-feed-host").getByRole("button");
  await entries.first().waitFor({timeout:2200});await css();
  for(const [k,v] of Object.entries(await geometry(".semio-event-feed-host :is(button,[role=button])")))test(k==="overflow"?!v:v,"feed "+k);
  await entries.first().press("Space");await entries.nth(1).press("Enter");
  test(JSON.stringify(await page.evaluate(()=>actions))===JSON.stringify(row.feedActions),"activation");
  await page.evaluate(()=>admin());
  const pane=page.locator("[data-space-id]").first();
  await pane.waitFor({timeout:2200});await css();
  const ids=await page.evaluate(()=>[...document.querySelectorAll("main [id]")].map(x=>x.id));
  test(new Set(ids).size===ids.length,"unique ids");
  for(const key of ["user","invite"]){
   const state=await geometry("[data-space-id=first] [data-"+key+"-id]");
   test(state.frame&&state.cells&&state.joined&&!state.overflow&&state.scroll,"admin "+key+" "+JSON.stringify(state));
  }
  await pane.locator("[data-user-id=member0] select").selectOption("author");
  const adminCases=JSON.parse(read("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛂️SpaceAdministration/🧪️tests/🧫️fixtures/🪟️pane/🔣️.json"));
  test(JSON.stringify(await page.evaluate(()=>intents))===JSON.stringify(adminCases.expected),"role intent");
  const summary=pane.locator("summary").first();
  await summary.press("Space");
  test(!(await pane.locator("[data-user-id=member0]").isVisible()),"collapse members");
  await summary.press("Enter");
  test(await pane.locator("[data-user-id=member0]").isVisible(),"expand members");
  const trigger=pane.locator("button[aria-expanded]").first();
  await trigger.click();
  const dialog=pane.locator("[role=alertdialog]");
  await dialog.waitFor({timeout:1700});
  test(await dialog.evaluate(el=>el.contains(document.activeElement)),"confirmation focus");
  await page.keyboard.press("Escape");
  test(await trigger.evaluate(el=>el===document.activeElement && !el.disabled),"restore focus");
  await page.evaluate(()=>maps());
  const map=page.locator("[data-slot=canvas-navigator]").first();
  await map.waitFor({timeout:1800});await css();
  await map.evaluate(el=>Promise.all(el.parentElement.getAnimations().map(anim=>anim.finished.catch(()=>{}))));
  const box=await map.boundingBox();
  test(box.height<=110&&box.width<=width&&box.x>=0&&box.y>=0&&box.y+box.height<=111,"bounded overview "+JSON.stringify([box,await map.evaluate(el=>[el.parentElement.className,getComputedStyle(el.parentElement).position,getComputedStyle(el.parentElement).insetInlineEnd,getComputedStyle(el.parentElement).bottom])]));
  const filters=await page.locator("filter").evaluateAll(els=>els.map(x=>x.id));
  test(new Set(filters).size===2,"window-local filters");
  await map.press("ArrowRight");await map.press("Control+ArrowLeft");
  test(await page.evaluate(()=>cameras[0].current.x===54&&cameras[1].current.x===50),"local key");
  await map.press("Home");
  test(await page.evaluate(()=>cameras[0].current.x===90),"center");
  await page.mouse.move(box.x+box.width/2,box.y+box.height/2);
  await page.mouse.down();await page.mouse.move(box.x+box.width*0.6,box.y+box.height/2);await page.mouse.up();
  test(await page.evaluate(()=>Math.abs(cameras[0].current.x-110)<1&&cameras[1].current.x===50),"scaled drag");
  await page.evaluate(({frameClasses,d})=>{
   const host=document.querySelector("main");host.replaceChildren();
   for(const cls of frameClasses){
    const frame=document.createElement("section");frame.style.height=d.height+"px";
    const area=document.createElement("div");area.className=cls;frame.append(area);host.append(frame);
   }
   window.drawDiagnostics(host.lastChild.firstChild,d.messages);
  },{frameClasses,d:JSON.parse(read(diagCases))});
  await page.waitForSelector("[data-slot=editor-diagnostics]",{timeout:1800});await css();
  test(await page.evaluate(()=>[...document.querySelectorAll("main>section")].every(s=>s.clientHeight===s.firstChild.clientHeight)),"host heights");
  const diagnostics=page.locator("[data-slot=editor-diagnostics]");
  test(await diagnostics.count()===1,"diagnostics available");
  if(await diagnostics.count()){
   test(await diagnostics.locator("li").count()===JSON.parse(read(diagCases)).messages,"all messages");
   test(await diagnostics.evaluate(d=>d.scrollHeight>d.clientHeight&&d.scrollWidth===d.clientWidth),"diagnostic bounds "+JSON.stringify(await diagnostics.evaluate(d=>[d.scrollHeight,d.clientHeight,d.scrollWidth,d.clientWidth,getComputedStyle(d).maxHeight,getComputedStyle(d).overflowY,d.parentElement.clientHeight,d.parentElement.className,d.className])));
   await diagnostics.locator("summary").press("Space");
   test(!await diagnostics.locator("li").first().isVisible(),"fold diagnostics");
  }
  await page.close();
 }
 if(failures.length)throw Error(JSON.stringify(failures.slice(0,12)));
 console.log("Passed lists, administration, filters and overview across six layouts");
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e.message.slice(0,600));process.exitCode=1});
