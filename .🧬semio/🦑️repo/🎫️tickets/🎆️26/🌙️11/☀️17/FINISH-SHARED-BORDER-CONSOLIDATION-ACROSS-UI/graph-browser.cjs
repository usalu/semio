const source=require("node:fs").readFileSync(require("node:path").join(__dirname,"document-browser.cjs"),"utf8");
const head=source.slice(0,source.indexOf("   const frameOf")).replace(" rows:elements", ' "../../../📂️editor-files/🟦️.ts":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📂️editor-files/🟦️.ts",operator:"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🎛️operator-inputs/🖱️editors/🟦️.tsx", "../🔌️Ports/⚛️react/🟦️.ts":"🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔌️Ports/⚛️react/🟦️.ts", "../📜️Scrollable/focus.ts":"🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/focus.ts", rows:elements');
const check=`
   cache["../🔌️Ports/⚛️react/🟦️.ts"]=cache["../../../⚛️react-port/🟦️.ts"]=cache["../⚛️react-port/🟦️.ts"]=react;
   cache["../🟦️.ts"]={operatorInputPress:()=>null};
   const root=get("react-dom/client").createRoot(document.querySelector("main"));
   window.place=(w,left,top)=>{
    document.querySelector("main").style.width=w+"px";
    root.render(h(get("operator").OperatorInputEditors,{
     labels:{edit:"Editor",apply:"Anwenden",reset:"Zurücksetzen"},size:{w,h:360},onSet:()=>{},
     editors:[{kind:"number",value:1,key:"k",height:20,width:30,top,left,choices:[]}]
    }));
   };
   window.place(156,120,38);
  },{cases,modules});
  await page.locator("[data-graph-input]").click();
  await page.waitForSelector("form");
`;
const styles=source.slice(source.indexOf("  const raw="),source.indexOf("  await page.addStyleTag"))+source.split("\n").find(x=>x.startsWith("  await page.addStyleTag"));
const tail=`
  for(const args of [[156,120,38],[600,500,330],[320,-11,156],[375,330,38],[1440,1395,38]]){
   const result=await page.evaluate(async a=>{
    window.place(...a);
    for(let i=0;i<4;i++)await new Promise(requestAnimationFrame);
    const form=document.querySelector("form"),box=form.getBoundingClientRect();
    return [box.x,box.y,box.right,box.bottom,form.scrollWidth-form.clientWidth,form.querySelectorAll("button").length,!!form.querySelector("svg[data-shared-border-overlay] path[d]"),getComputedStyle(form).position,form.style.cssText];
   },args);
   const [x,y,right,bottom,overflow,count,painted]=result;
   assert.ok((args[2]>180?bottom===args[2]:y===args[2]+20)&&x>=0&&y>=0&&right<=args[0]&&bottom<=360&&overflow===0&&count===2&&painted,JSON.stringify({result,args}));
  }
  await page.keyboard.press("Escape");
  assert.ok(await page.locator("[data-graph-input]").evaluate(e=>e===document.activeElement));
  console.log("Graph passed",deviceScaleFactor,hasTouch);
`;
Function("require",head+check+styles+tail+source.slice(source.indexOf("  await page.close()")))(require);
