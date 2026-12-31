const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const ui = "🧰️framework/🔨️modules/🖱️ui";

async function main() {
  const css = ui + "/🧵️styles/🎨️.css";
  const compiler = await require("@tailwindcss/node").compile(fs.readFileSync(css, "utf8"), { base: path.dirname(path.resolve(css)), onDependency() {} });
  const bundle = await require("esbuild").build({
    stdin: { resolveDir: process.cwd(), loader: "tsx", contents: `
      import React, { useState } from "react";
      import { createRoot } from "react-dom/client";
      import { Layout } from "./${ui}/🧱️elements/📐️Layout/🟦️.tsx";
      import { PanelChromeTabBar } from "./${ui}/🎯️targets/⚛️react/📑️panel-chrome-tab-bar/🟦️.tsx";
      import { singleTreeLeaf } from "./${ui}/🧱️elements/🧭️PanelTabBar/🟦️.tsx";
      import { ShellScopeProvider, createShellScope } from "./${ui}/🧱️elements/🐚️ShellScope/🟦️.tsx";
      import { UiMobileProvider } from "./${ui}/🔨️modules/📱️ui-mobile-context/🟦️.tsx";
      import { createMemoryStoragePort } from "./${ui}/🔨️modules/🗄️storage-port/🟦️.ts";
      const icon=()=> <span aria-hidden>◇</span>;
      const tabs=Array.from({length:8},(_,n)=>singleTreeLeaf({id:"tab"+n,icon,name:"Inspect "+n,tree:{sections:[{id:"section"+n,label:"Section "+n,items:Array.from({length:60},(_,i)=>({id:"item"+n+"-"+i,label:"",control:<button data-row={n+"-"+i}>Entry {n} {i}</button>}))}]}}));
      const scope=createShellScope({storage:createMemoryStoragePort(),initialLocale:"en"});
      scope.rootRef.current=document.body; scope.portalLayerRef.current=document.querySelector("aside");
      function App(){
        const [visible,setVisible]=useState(true),[active,setActive]=useState(["tab0"]);
        const props={visible,onVisibleChange:setVisible,tabs,activeTabPath:active,onActiveTabPathChange:setActive};
        const bar=<PanelChromeTabBar anchor="top-left" {...props}/>;
        return <ShellScopeProvider scope={scope}><UiMobileProvider mobile={window.testMobile}>
          <Layout mobile={window.testMobile} navbar={<div data-fixture-navbar style={{height:32,display:"flex"}}>{bar}<button data-reopen onClick={()=>setVisible(true)}>Open</button></div>}
            footer={<div data-fixture-footer style={{height:24}}>Status</div>}
            panels={window.testMobile?undefined:{"top-left":{...props,size:260,onSizeChange:()=>{},tabBarHost:"chrome"}}}
            mobilePanel={window.testMobile?props:undefined} canvas={<div data-fixture-canvas>Canvas</div>}/>
        </UiMobileProvider></ShellScopeProvider>;
      }
      createRoot(document.querySelector("main")).render(<App/>);
    ` },
    bundle: true, jsx: "automatic", write: false, define: { "process.env.NODE_ENV": '"production"' }, logLevel: "silent",
  });
  const browser = await require("playwright").chromium.launch({ channel: "chromium", headless: true, args: ["--disable-gpu"] });
  try {
    for (const [width,height,mobile] of [[1440,900,false],[768,600,false],[375,812,true]]) {
      const page = await browser.newPage({ viewport: { width,height }, hasTouch: mobile });
      page.on("pageerror",error=>console.error("PAGE",error.message));
      await page.setContent('<!doctype html><html lang="en"><body class="semio-scope"><main style="position:fixed;inset:0"></main><aside></aside></body></html>');
      await page.evaluate(mobile=>window.testMobile=mobile,mobile);
      await page.addScriptTag({ content: bundle.outputFiles[0].text });
      await page.waitForSelector('[data-slot="panel"]');
      const style=await page.addStyleTag({ content:" " }),tokens=new Set();
      for (let i=0;i<5;i++) {
        const classes=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(element=>[...element.classList]));
        classes.forEach(value=>tokens.add(value));
        await style.evaluate((node,value)=>node.textContent=value,compiler.build([...tokens]));
        await page.waitForTimeout(150);
      }
      await page.locator("#section0").focus(); await page.keyboard.press("Enter");
      await page.waitForTimeout(300);
      const panel=page.locator('[data-slot="panel"]');
      const first=page.locator('[data-row="0-0"]'),last=page.locator('[data-row="0-59"]');
      await first.waitFor({state:"visible"});
      const opened=await panel.boundingBox();
      const before=await first.evaluate(element=>{const scrollers=[];for(let node=element.parentElement;node;node=node.parentElement){const style=getComputedStyle(node);if((style.overflowY==="auto"||style.overflowY==="scroll")&&node.scrollHeight>node.clientHeight)scrollers.push(node.dataset.slot)}return scrollers;});
      assert.ok(before.length>0,JSON.stringify({width,before}));
      const seam=await page.evaluate(()=>{
        const rows=[...document.querySelectorAll('[data-slot="tree-property-item"]')].filter(row=>row.querySelector('[data-row]')).slice(0,2).map(row=>row.getBoundingClientRect());
        const paths=[...document.querySelectorAll('[data-shared-border-segment]')].filter(path=>getComputedStyle(path).stroke!=="none");
        return {gap:rows[1].top-rows[0].bottom,paths:paths.length};
      });
      assert.ok(Math.abs(seam.gap)<1&&seam.paths>0,JSON.stringify({width,seam}));
      await first.focus(); await page.keyboard.press("PageDown"); await page.waitForTimeout(300); assert.ok(await page.locator("[data-slot=tree]").evaluate(node=>node.scrollTop)>0, `keyboard scrolling at width ${width}`);
      await last.scrollIntoViewIfNeeded();
      const reach=await last.evaluate(element=>{const row=element.getBoundingClientRect();return [...function*(node){while(node){const style=getComputedStyle(node);if(["auto","scroll","hidden","clip"].includes(style.overflowY)){const rect=node.getBoundingClientRect();yield {slot:node.dataset.slot,top:rect.top,bottom:rect.bottom}}node=node.parentElement}}(element.parentElement)].map(frame=>({...frame,visible:row.top>=frame.top-1&&row.bottom<=frame.bottom+1}));});
      assert.ok(reach.every(frame=>frame.visible),JSON.stringify({width,reach}));
      await last.focus();
      assert.equal(await last.evaluate(element=>element===document.activeElement),true);
      await page.getByText("Section 0",{exact:true}).scrollIntoViewIfNeeded();
      await page.locator("#section0").focus(); await page.keyboard.press("Enter");
      await page.waitForTimeout(150);
      assert.equal(await first.isVisible(),false);
      const folded=await panel.boundingBox();
      if(!mobile)assert.ok(folded.height<opened.height,JSON.stringify({width,opened,folded}));
      await page.locator("#section0").focus(); await page.keyboard.press("Enter");
      await first.waitFor({state:"visible"});
      await page.locator('[data-tab-id="tab1"]').click();
      await page.getByText("Section 1",{exact:true}).waitFor({state:"visible"});
      assert.equal(await panel.getAttribute("data-active-tab-id"),"tab1");
      await page.getByText("Section 1",{exact:true}).click();
      await page.locator('[data-row="1-0"]').waitFor({state:"visible"});
      await page.locator('[data-tab-id="tab0"]').click();
      await page.getByText("Section 0",{exact:true}).waitFor({state:"visible"});
      assert.equal(await panel.getAttribute("data-active-tab-id"),"tab0");
      if(mobile){
        await page.keyboard.press("Escape");
        await panel.waitFor({state:"detached"});
        await page.locator("[data-reopen]").click();
        await panel.waitFor({state:"visible"});
      }
      console.log(JSON.stringify({width,height,mobile,opened,folded,scroll:before}));
      await page.close();
    }
  } finally { await browser.close(); }
}
main().catch(error=>{console.error(error);process.exitCode=1;});
