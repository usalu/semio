const path = require("node:path"), fs = require("node:fs"), assert = require("node:assert/strict");
async function run(){
 const bundle=await require("esbuild").build({
   stdin:{resolveDir:process.cwd(),loader:"tsx",contents:`
    import {createRoot} from "react-dom/client";
    import {useState,useRef} from "react";
    import {notePanelKeyboardOpenV1,usePanelKeyboardOpenV1} from "./🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/⌨️keyboard-open/🟦️.ts";
    function Host({root,search}) {
      const [visible,open]=useState(false), body=useRef(null), anchor="bottom-middle";
      const escape=usePanelKeyboardOpenV1({root,anchor,tabId:"command",visible,body,onClose:()=>open(false)});
      return visible ? <div ref={body} onKeyDown={escape}><div tabIndex={-1} data-slot="scroll-area">{search && <input type="search"/>}</div></div>
        : <section data-slot="panel-chrome-tab-bar" data-anchor={anchor}><button data-tab-id="command" onClick={e=>{notePanelKeyboardOpenV1(e,root,anchor);open(true)}}>Tools</button></section>
    }
    for(const root of document.querySelectorAll("main")) createRoot(root).render(<Host root={root} search={root.id==="search"}/>);
   `},bundle:true,format:"esm",jsx:"automatic",write:false,define:{"process.env.NODE_ENV":'"production"'},logLevel:"silent",
 });
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 try {
  const page=await browser.newPage();
  page.setDefaultTimeout(3000);
  await page.setContent('<main id="empty"></main><main id="search"></main>');
  await page.addScriptTag({type:"module",content:bundle.outputFiles[0].text});
  for(const key of ["Enter","Space"])for(const id of ["search","empty"]){
    const button=page.locator("#"+id+" button");
    await button.press(key);
    await page.locator("#"+id+(id==="search"?" input:focus":" [data-slot]:focus")).waitFor({state:"attached"});
    await page.keyboard.press("Escape");
    await button.waitFor();
    assert(await button.evaluate(el=>el===document.activeElement));
  }
  await page.locator("#search button").click();
  await page.locator("input").waitFor();
  assert.equal(await page.locator("input:focus").count(),0);
  console.log("Enter, Space, Escape and pointer focus passed across two shell roots");
 } finally { await browser.close(); }
}
run().catch(error=>{console.error(error);process.exitCode=1;});
