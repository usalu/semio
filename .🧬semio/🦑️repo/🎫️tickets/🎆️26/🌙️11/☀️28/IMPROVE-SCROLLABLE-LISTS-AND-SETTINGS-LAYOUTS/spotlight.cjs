const { chromium } = require("playwright");
const { build } = require("esbuild");
const { compile } = require("tailwindcss");
const { readFileSync } = require("node:fs");
const { resolve } = require("node:path");
const assert = require("node:assert/strict");

async function main() {
  const source = process.argv[2] ?? "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🪄️catalogue-spotlight/🟦️.tsx";
  const component = readFileSync(source, "utf8");
  const compiler = await compile("@theme { --spacing: 0.25rem; } @utility w-layout-floating-menu-sm {width:var(--layout-floating-menu-sm)} @tailwind utilities;");
  const css = compiler.build(component.split(/[\s"'`]+/));
  const bundle = await build({
    write: false, bundle: true, jsx: "automatic", stdin: { loader: "tsx", resolveDir: process.cwd(), contents: `
      import React from "react";
      import {createRoot} from "react-dom/client";
      import {FlowSpotlight} from ${JSON.stringify(resolve(source))};
      const items = Array.from({length:30}, (_,i)=>({kind:'input',name:'Row '+String(i).padStart(2,'0'),abbreviation:String(i),summary:'',icon:''}));
      createRoot(document.querySelector('#pane')).render(<FlowSpotlight state={{screen:{x:299,y:127},world:{x:4,y:5}}} sections={[{title:'Test',id:'test',items}]} onClose={()=>{}} onPreview={()=>{}} onCommit={row=>window.committed=row.name}/>);
    `}, plugins: [{ name: "controls", setup(b) {
      b.onResolve({filter:/^@semio-tech\/ui-react$/},()=>({namespace:"test",path:"controls"}));
      b.onLoad({filter:/.*/,namespace:"test"},()=>({resolveDir:process.cwd(),loader:"tsx",contents:`
        import React from 'react';
        export const Surface=React.forwardRef(({overlay,level,fill,...p},r)=><div ref={r} data-menu {...p}/>);
        export const Input=p=><input {...p}/>;
        export const useLabel=s=>s, cn=(...xs)=>xs.filter(Boolean).join(' '), sharedBorderlessBoxProps={}, floatingMenuItemClass='block', floatingMenuSurfaceClass='', borderNormalBottomClass='';
      `}));
    }}]});
  const browser = await chromium.launch().catch(() => chromium.launch({ channel: "chrome" }));
  try {
    const page=await browser.newPage({viewport:{width:800,height:600}});
    await page.setContent('<style>'+css+' :root{--layout-floating-menu-sm:275px} #pane{position:relative;overflow:hidden;width:300px;height:128px} [role=option]{display:block;height:24px} </style><div id="pane"></div>');
    await page.addScriptTag({content:bundle.outputFiles[0].text});
    const menu = page.locator("[data-menu]"), list = page.getByRole("listbox");
    await menu.waitFor();
    async function check() {
      const pane=await page.locator("#pane").boundingBox(), box=await menu.boundingBox();
      assert.ok(box.x>=pane.x && box.y>=pane.y && box.x+box.width<=pane.x+pane.width+1 && box.y+box.height<=pane.y+pane.height+1,JSON.stringify({pane,box}));
    }
    await check();
    const input=page.locator("input");
    await input.press("ArrowDown");
    await check();
    await page.locator("#pane").evaluate(el=>Object.assign(el.style,{width:"190px",height:"92px"}));
    await check();
    for(let i=0;i<30;i++) await input.press("ArrowDown");
    assert.ok(await list.evaluate(el=>el.scrollTop>0 && el.scrollHeight>el.clientHeight));
    await input.press("Enter");
    assert.equal(await page.evaluate(()=>window.committed),"Row 29");
    console.log("PASS collapsed / expanded / resized / keyboard scroll and commit");
  } finally {await browser.close();}
}
main().catch(error=>{console.error(error);process.exitCode=1});
