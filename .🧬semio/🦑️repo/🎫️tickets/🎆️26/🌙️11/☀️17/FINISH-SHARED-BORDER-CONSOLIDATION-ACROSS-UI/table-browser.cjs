const source=require("node:fs").readFileSync(require("node:path").join(__dirname,"document-browser.cjs"),"utf8");
const head=source.slice(0,source.indexOf("   const frameOf")).replace(" rows:elements", ' "buttons": "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔳️ButtonGroup/🟦️.tsx", "table": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/📊️table-window/🟦️.ts", "../📝️form-control-presentation/🟦️.ts": "🧰️framework/🔨️modules/🖱️ui/🔨️modules/📝️form-control-presentation/🟦️.ts", "../🌈️surface-presentation/🟦️.ts": "🧰️framework/🔨️modules/🖱️ui/🔨️modules/🌈️surface-presentation/🟦️.ts", "../🖱️interaction-presentation/🟦️.ts": "🧰️framework/🔨️modules/🖱️ui/🔨️modules/🖱️interaction-presentation/🟦️.ts", "../../🔨️modules/🎛️chrome-control-presentation/🟦️.ts": "🧰️framework/🔨️modules/🖱️ui/🔨️modules/🎛️chrome-control-presentation/🟦️.ts", "../../🔨️modules/🧬️style-variants/🟦️.ts": "🧰️framework/🔨️modules/🖱️ui/🔨️modules/🧬️style-variants/🟦️.ts", rows:elements');
const check=`
   cache["../🏷️class-name-composition/🟦️.ts"]=get("../../🔨️modules/🏷️class-name-composition/🟦️.ts");
   cache["../📏️border-presentation/🟦️.ts"]=get("../../🔨️modules/📏️border-presentation/🟦️.ts");
   cache["../🔌️Ports/⚛️react/🟦️.ts"]={reactHostPort:react};
   cache["../../🔨️modules/⌨️control-hotkey-presentation/🟦️.tsx"]={ControlHotkeyBadge:()=>null};
   cache["../🏷️Label/🟦️.tsx"]={useControlLabels:()=>({})};
   cache["../🔣️Icons/🟦️.tsx"]={renderControlIcon:()=>h("svg",{width:16,height:16})};
   cache["../🌳️Tree/📏️row-alignment/🟦️.tsx"]={PropertyValueColumnContext:react.createContext(false)};
   cache["../🪟️tree-windows/🟦️.ts"]={TABLE_COLUMN_WINDOW_WIDTH_PX:192};
   const {ButtonGroup,ButtonGroupItem}=get("buttons");
   const {tableWindowColumnTemplate,tableWindowRowPx}=get("table");
   const pitch=tableWindowRowPx(24,matchMedia("(pointer: coarse)").matches);
   const rowsToDraw=${require("node:fs").readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/📊️table-picks/columns.json","utf8")};
   get("react-dom/client").createRoot(document.querySelector("main")).render(rowsToDraw.map(({leading,columns,trailing,actions,tracks,frozen},id)=>
    h("div",{key:id,style:{width:320,overflow:"auto"}},h("div",{className:"w-max min-w-full"},
     [0,1].map(n=>h("div",{key:n,role:"row",className:"grid min-w-0","data-shared-border-frame":"","data-shared-border-edges":"bottom",style:{gridTemplateColumns:tableWindowColumnTemplate(columns,actions,leading,trailing,pitch,frozen),height:pitch}},
      tracks.map((track,k)=>h("div",{key:k,"data-shared-border-cell":"",className:"flex min-w-0 items-stretch"},n===1&&track==="actions"?h(ButtonGroup,{className:"h-full w-full"},Array.from({length:actions},(_,i)=>h(ButtonGroupItem,{key:i,variant:"ghost","aria-label":String(i)}))):String(track)))))))));
  },{cases,modules});
  await page.waitForSelector("[role=row]");
`;
const styles=source.slice(source.indexOf("  const raw="),source.indexOf("  await page.addStyleTag"))+source.split("\n").find(x=>x.startsWith("  await page.addStyleTag"));
const tail=`
  const expected=${JSON.stringify(require("./../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/📊️table-picks/columns.json").filter(c=>c.actions>0).map(c=>c.actions))};
  const result=await page.evaluate(async()=>{
    for(let i=0;i<5;i++)await new Promise(r=>requestAnimationFrame(r));
    return [...document.querySelectorAll("[data-slot=button-group]")].map(group=>{
      const buttons=[...group.querySelectorAll("button")].map(b=>b.getBoundingClientRect());
      const rect=group.getBoundingClientRect(),row=group.closest("[role=row]"),header=row.previousElementSibling;
      return [buttons.length,buttons[0].x-rect.x,buttons.at(-1).right-rect.right,buttons.slice(1).map((b,i)=>b.x-buttons[i].right),row.getBoundingClientRect().right-rect.right,header.getBoundingClientRect().right-rect.right,rect.width,rect.height];
    });
  });
  assert.ok(result.length===expected.length&&result.every(([n,a,b,gaps,row,header,w,h],i)=>n===expected[i]&&[a,b,...gaps,row,header].every(v=>Math.abs(v)<0.1)&&w===n*h&&h===(hasTouch?44:24)),JSON.stringify(result));
  console.log("Table groups passed",deviceScaleFactor,hasTouch,result.map(r=>r[6]));
`;
Function("require",head+check+styles+tail+source.slice(source.indexOf("  await page.close()")))(require);
