const source=require("node:fs").readFileSync(require("node:path").join(__dirname,"document-browser.cjs"),"utf8");
const head=source.slice(0,source.indexOf("   const frameOf")).replace(" rows:elements", ' stack:"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🎛️controls/🟦️.tsx",conn:"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🔌️keyboard-connection/🟦️.tsx",ev:"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/⏳️evaluation/🟦️.tsx",bar:"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🗂️cluster-level/🧭️path-bar/🟦️.tsx",help:"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/❔️shortcut-help/🟦️.tsx",dialog:"🧰️framework/🔨️modules/🖱️ui/🧱️elements/💬️Dialog/🟦️.tsx", rows:elements');
const check=`
   cache["../../../⚛️react-port/🟦️.ts"]=react;
   for(const name of ["@semio-tech/framework","../../🗒️annotations/🟦️.ts","../../🎥️camera/🟦️.ts","../📞️functions/🟦️.ts","../🟦️.ts","../../🔨️modules/🌈️surface-presentation/🟦️.ts"])cache[name]={};
   cache["../🪢️SharedBorderRow/🟦️.tsx"]=rows;
   cache["../../🔨️modules/🧭️flow-direction-context/🟦️.tsx"]={useFlow:()=>({inline:"ltr"})};
   cache["../🏷️Label/🟦️.tsx"]={useLabel:()=>"Close"};
   cache["../🐚️ShellScope/🟦️.tsx"].useShellFloatingSurfaceHost=()=>document.querySelector("section");
   cache["../🔣️Icons/🟦️.tsx"]={CloseIconAlt:()=>h("span",null,"x")};
   Object.assign(cache["@semio-tech/ui-react"],get("dialog"));
   cache["@semio-tech/ui/modules/keybinding-text-interpretation"]={keybindingPlatformUsesMetaV1:()=>false};
   cache["../🧩️extension-texts/🟦️.ts"]={catalogueText:(x,l)=>x[l]};
   cache["./🔣️.json"]={default:${require("node:fs").readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/❔️shortcut-help/🔣️.json","utf8")}};
   const labels={ path: "Cluster path", root: "Document", readOnly: "Read only", addInput: "Add input", addOutput: "Add output", item: "Item", previousItem: "Previous item", nextItem: "Next item", round: "Round", previousRound: "Previous round", nextRound: "Next round", loading: "Loading values", cancel: "Cancel", ports: "Ports", inputs: "Inputs", outputs: "Outputs", portName: "Name", list: "List", moveUp: "Up", moveDown: "Down", remove: "Remove" };
   labels.addInput="Eingangsanschlusshinzufügen";
   cache["../🧰️graph-core/🟦️.ts"]={};
   const connections={open:"Connect",sourceNode:"Source",sourcePort:"Source port",targetNode:"Target",targetPort:"Target port",choose:"Choose source",connect:"Apply",cancel:"Cancel"};
   const levels={crumbs:[{id:"a",name:"LangfristigeProjektkonfiguration"},{id:"b",name:"Scale"}],pick:{item:0,round:0},page:{items:12,rounds:2,item:0,round:0,loading:true,done:7,total:17},ports:{inputs:Array.from({length:8},(_,i)=>({id:String(i),name:"Anschluss"+i,list:false})),outputs:[]},changePort:()=>{}};
   const root=get("react-dom/client").createRoot(document.querySelector("main"));
   function Graph(){
     const [open,setOpen]=react.useState(false);
     return h(get("stack").GraphControls,null,
      h(get("ev").GraphEvaluationBar,{evaluation:{phase:"running",done:5,total:8},labels:{computing:"Computing",of:"of",cancel:"Cancel"}}),
      h(rows.SharedBorderRow,{framed:false,wrap:true},
       h(get("help").GraphShortcutHelp,{language:cases.locale,open,onOpenChange:setOpen}),
       h(get("conn").FlowKeyboardConnection,{labels:connections,nodes:[],edges:[]})
      ),h(get("bar").ClusterPathBar,{levels,labels,editable:true}));
   }
   root.render(h(Graph));
  },{cases:{locale:hasTouch?"de":"en"},modules});
  await page.getByRole("button",{name:"Ports",exact:true}).click();
  await page.getByTestId("flow-connect-open").click();
  await page.locator("[data-graph-shortcut-help]").click();
  await page.waitForSelector("[data-graph-shortcuts]");
`;
const styles=source.slice(source.indexOf("  const raw="),source.indexOf("  await page.addStyleTag"))+'  await page.addStyleTag({content:compiler.build([...new Set(raw)])});';
const tail=`
  const layout=${require("node:fs").readFileSync("🧰️framework/🔨️modules/🖱️ui/🧱️elements/💬️Dialog/🧪️tests/🧩️component/🔹️shared-border-padding/layout.json","utf8")};
  const inspect=async width=>{
   await page.setViewportSize({width,height:360});
   await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));
   await page.waitForFunction(()=>document.getAnimations().every(a=>a.playState!=="running"||a.effect.getTiming().iterations===Infinity));
   const result=await page.evaluate(()=>{
    const nav=document.querySelector("[data-graph-controls]"),dialog=document.querySelector("[role=dialog]"),content=dialog.querySelector("[data-graph-shortcuts]");
    const report=box=>[box.scrollWidth-box.clientWidth,Math.round(box.getBoundingClientRect().right),box.clientHeight,box.scrollHeight,box.tagName];
    const boxes=[nav,nav.firstElementChild,dialog,content];
    const sizes=Array.from(nav.querySelectorAll("button,input:not([type=checkbox])"),b=>b.getBoundingClientRect().height);
    const css=getComputedStyle(dialog),rect=dialog.getBoundingClientRect();
    const debug={x:rect.x,y:rect.y,w:rect.width,h:rect.height,border:css.borderWidth,translate:css.translate,transform:css.transform,max:css.maxWidth,min:css.minWidth,left:css.left,width:css.width,body:document.body.clientWidth,inner:window.innerWidth,grid:css.gridTemplateColumns,children:[...dialog.children].map(c=>[c.tagName,c.getBoundingClientRect().width,c.scrollWidth])};
    const close=dialog.querySelector("[data-slot=dialog-close]").getBoundingClientRect();
    const header=dialog.querySelector("[data-slot=dialog-title]").getBoundingClientRect();
    debug.close=[close.width,close.height,header.right,close.x];
    const detail=e=>[e.tagName,e.className?.toString().slice(0,39),Math.round(e.getBoundingClientRect().right),e.offsetWidth,e.offsetHeight,getComputedStyle(e).minHeight];
    debug.short=[...nav.querySelectorAll("button,input:not([type=checkbox])")].filter(b=>b.offsetHeight<44).slice(0,3).map(detail);
    debug.wide=[...nav.querySelectorAll("*"),...content.querySelectorAll("*")].filter(b=>b.getBoundingClientRect().right>(b.closest("[data-graph-shortcuts]")?rect.right:innerWidth)+0.01).slice(0,4).map(detail);
    return {debug,boxes:boxes.map(report),short:Math.min(...sizes),paint:[nav,dialog].map(b=>!!b.querySelector("svg[data-shared-border-overlay] path[d]"))};
   });
   assert.ok(result.boxes.every(([over,right,height])=>over===0&&right<=width+1&&height>0)&&result.paint.every(Boolean)&&result.short>=44&&result.debug.close[0]>=layout.closeMinimum&&result.debug.close[1]>=layout.closeMinimum&&result.debug.close[2]<=result.debug.close[3],JSON.stringify({result,width}));
  };
  for(const w of new Set([...layout.viewportWidths,...${JSON.stringify(JSON.parse(require("node:fs").readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🔌️keyboard-connection/🧪️tests/🔣️.json","utf8")).widths)}]))await inspect(w);
  const title=page.locator("h3 button").first();
  await title.focus();
  await title.press("Enter");
  assert.equal(await title.getAttribute("aria-expanded"),"false");
  await page.keyboard.press("Escape");
  await page.waitForSelector("[role=dialog]",{state:"hidden"});
  await page.waitForFunction(()=>document.activeElement?.hasAttribute("data-graph-shortcut-help"));
  const field=page.getByRole("textbox").last();
  await field.focus();
  await field.press("Escape");
  await page.waitForFunction(()=>document.activeElement?.textContent==="Ports");
  console.log("Navigation passed",deviceScaleFactor,hasTouch);
`;
Function("require",head+check+styles+tail+source.slice(source.indexOf("  await page.close()")))(require);
