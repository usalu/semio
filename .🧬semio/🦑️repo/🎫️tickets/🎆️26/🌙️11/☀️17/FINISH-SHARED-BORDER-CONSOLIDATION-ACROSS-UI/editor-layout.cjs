const fs = require("node:fs");
const React = require("react");
const ts = require("typescript");
const { renderToStaticMarkup } = require("react-dom/server");
const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const ui = "🧰️framework/🔨️modules/🖱️ui/";
const read = file => fs.readFileSync(ui+file,"utf8");
const source = ts.createSourceFile("row.tsx", read("🧱️elements/🌳️Tree/📏️row-alignment/🟦️.tsx"),ts.ScriptTarget.Latest);
const row = source.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name.text==="TreeValueRow");
const js = ts.transpileModule(row.getText(source),{fileName:"row.tsx",compilerOptions:{target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.React,module:ts.ModuleKind.CommonJS}}).outputText;
const Row = Function("exports","React","useSharedBorderFrameRef","cn","uiSpacingLen","STYLING_DOM",js+";return TreeValueRow")({},React,()=>null,(...names)=>names.join(" "),v=>v,{controlValueColumnUiSpacing:"7rem",windowMeasureValueColumnUiSpacing:"6rem"});
const css=read("🎨️styling/🖌️ui/🎨️.css");
const chrome=read("🔨️modules/🎨️chrome-class-names/🟦️.ts");
const classes=name=>chrome.split(name+' = "')[1].split('"')[0];
const container=css.slice(css.indexOf('[data-slot="control-tree"],\n[data-slot="window-measures-tree"]'),css.indexOf("/* 🎯️ Every small control"));
const layout=".grid{display:grid}.min-w-0{min-width:0}.w-full{width:100%}.overflow-auto{overflow:auto}.overflow-y-auto{overflow-y:auto}.overscroll-contain{overscroll-behavior:contain}.items-stretch{align-items:stretch}input{box-sizing:border-box;width:100%;height:28px}.pane{height:80px}body{margin:0}";
(async()=>{
  const browser=await chromium.launch({executablePath:chromium.executablePath(),headless:true,args:["--disable-gpu"]});
  try {
    const page=await browser.newPage();
    for(const [tree,slot] of [["control-tree","control-tree-row"],["window-measures-tree","window-measure-tree-row"]]){
      for(const width of [150,300,480]){
        const rows=Array.from({length:8},(_,key)=>renderToStaticMarkup(React.createElement(Row,{slot,left:"Offset",right:React.createElement("input",{"aria-label":"Offset"})}))).join("");
        await page.setContent('<style>'+layout+container+'</style><div class="pane '+classes("windowMeasuresBodyClass")+'" style="width:'+width+'px"><section data-slot="'+tree+'">'+rows+'</section></div>');
        const result=await page.evaluate(()=>{
          const pane=document.querySelector(".pane");
          const rows=document.querySelectorAll("[data-shared-border-frame]");
          const [a,b]=Array.from(rows[0].children,e=>e.getBoundingClientRect());
          const gap=rows[1].getBoundingClientRect().top-rows[0].getBoundingClientRect().bottom;
          pane.scrollTop=42;
          return {stacked:b.top>a.top,gap,between:b.top>a.top?b.top-a.bottom:b.left-a.right,overflow:pane.scrollWidth-pane.clientWidth,scroll:pane.scrollTop,contain:getComputedStyle(pane).overscrollBehaviorY};
        });
        assert.deepEqual(result,{stacked:width===150,gap:0,between:0,overflow:0,scroll:42,contain:"contain"});
        console.log(tree,width,result);
      }
    }
  } finally {await browser.close();}
})().catch(error=>{console.error(error);process.exitCode=1});
