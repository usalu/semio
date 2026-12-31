const fs=require("node:fs"),path=require("node:path"),assert=require("node:assert/strict");
const ui="🧰️framework/🔨️modules/🖱️ui";
async function main(){
 const compiler=await require("@tailwindcss/node").compile(fs.readFileSync(ui+"/🧵️styles/🎨️.css","utf8"),{base:path.dirname(path.resolve(ui+"/🧵️styles/🎨️.css")),onDependency(){}});
 const bundle=await require("esbuild").build({stdin:{resolveDir:process.cwd(),loader:"tsx",contents:`
 import React from "react";import {createRoot} from "react-dom/client";
 import {Default,Mobile} from "./${ui}/🧱️elements/📐️Layout/📖️stories/🧪️.story.tsx";
 import {ShellScopeProvider,createShellScope} from "./${ui}/🧱️elements/🐚️ShellScope/🟦️.tsx";
 import {UiMobileProvider} from "./${ui}/🔨️modules/📱️ui-mobile-context/🟦️.tsx";
 import {createMemoryStoragePort} from "./${ui}/🔨️modules/🗄️storage-port/🟦️.ts";
 const scope=createShellScope({storage:createMemoryStoragePort(),initialLocale:"en"});scope.rootRef.current=document.body;scope.portalLayerRef.current=document.querySelector("aside");
 const Story=window.testMobile?Mobile.render:Default.render;
 createRoot(document.querySelector("main")).render(<ShellScopeProvider scope={scope}><UiMobileProvider mobile={window.testMobile}><Story/></UiMobileProvider></ShellScopeProvider>);
 `},loader:{".css":"empty"},bundle:true,jsx:"automatic",write:false,define:{"process.env.NODE_ENV":'"production"'},logLevel:"silent"});
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 try{for(const [width,height,mobile] of [[1440,900,false],[375,812,true]]){
 const page=await browser.newPage({viewport:{width,height},hasTouch:mobile}),errors=[];page.on("pageerror",e=>errors.push(e.message));
 await page.setContent('<!doctype html><html lang="en"><body class="semio-scope"><main></main><aside></aside></body></html>');await page.evaluate(m=>window.testMobile=m,mobile);await page.addScriptTag({content:bundle.outputFiles[0].text});
 const style=await page.addStyleTag({content:" "}),tokens=new Set();for(let i=0;i<6;i++){(await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]))).forEach(t=>tokens.add(t));await style.evaluate((node,v)=>node.textContent=v,compiler.build([...tokens]));await page.waitForTimeout(150);}
 assert.deepEqual(errors,[]);
 const rect=async selector=>page.locator(selector).first().boundingBox(), near=(a,b)=>assert.ok(Math.abs(a-b)<1,JSON.stringify({a,b}));
 const navbar=await rect('[data-slot="navbar"]'),footer=await rect('[data-slot="footer"]'),windows=page.locator('[data-slot="window"]'),first=await windows.nth(0).boundingBox();
 near(first.y,navbar.y+navbar.height);near(first.y+first.height,footer.y);
 const seams=await page.evaluate(({mobile})=>{
   const segments=[];
   for(const e of document.querySelectorAll("[data-shared-border-segment]")){
     if(!e.getClientRects().length || getComputedStyle(e).stroke==="none")continue;
     let hidden=false;for(let n=e;n;n=n.parentElement){let s=getComputedStyle(n);if(s.display==="none"||s.visibility==="hidden"||+s.opacity===0){hidden=true;break;}}if(hidden)continue;
     const m=e.getScreenCTM();if(!m)continue;
     const parts=[...e.getAttribute("d").matchAll(/([ML])\s*(-?[\d.]+)\s+(-?[\d.]+)/g)];let prior=null;
     for(const [,command,x,y] of parts){const p={x:m.a*+x+m.c*+y+m.e,y:m.b*+x+m.d*+y+m.f};if(command==="L"&&prior)segments.push([prior,p]);prior=p;}
   }
   const specs=mobile?[{name:"mobile navbar-panel",axis:"h",at:45,from:100,to:300},{name:"mobile panel-footer",axis:"h",at:782,from:100,to:300}]:[{name:"navbar-window",axis:"h",at:30,from:300,to:500},{name:"window split",axis:"v",at:719,from:200,to:700},{name:"window-footer",axis:"h",at:838,from:100,to:700}];
   return specs.map(spec=>{const counts=[];for(let p=spec.from+.5;p<spec.to;p++){counts.push(segments.filter(([a,b])=>spec.axis==="h"?Math.abs(a.y-spec.at)<.1&&Math.abs(b.y-spec.at)<.1&&p>Math.min(a.x,b.x)&&p<Math.max(a.x,b.x):Math.abs(a.x-spec.at)<.1&&Math.abs(b.x-spec.at)<.1&&p>Math.min(a.y,b.y)&&p<Math.max(a.y,b.y)).length)}return {...spec,min:Math.min(...counts),max:Math.max(...counts),samples:counts.length};});
 },{mobile});
 for(const seam of seams)assert.deepEqual([seam.min,seam.max],[1,1],JSON.stringify(seam));
 console.log("SEAMS",JSON.stringify(seams));
 if(mobile){
   const panel=await rect('[data-slot="panel"]');near(panel.y,navbar.y+navbar.height);near(panel.y+panel.height,footer.y);near(panel.x,0);near(panel.width,width);
   await page.getByRole("button",{name:"Panel",exact:true}).focus();await page.keyboard.press("Enter");
   assert.equal(await page.locator('[data-slot="panel"]').count(),0);
   assert.equal(await windows.nth(0).isVisible(),true);
   await page.keyboard.press("Enter");await page.locator('[data-slot="panel"]').waitFor({state:"visible"});
 } else {
   const second=await windows.nth(1).boundingBox();near(first.x+first.width,second.x);near(second.x+second.width,width);
   const button=page.getByRole("button",{name:"Workbench",exact:true});await button.focus();await page.keyboard.press("Enter");
   await page.getByText("Explorer content",{exact:true}).waitFor({state:"visible"});
   const panel=await rect('[data-slot="panel"]');near(panel.x,0);
   await button.focus();await page.keyboard.press("Enter");await page.getByText("Explorer content",{exact:true}).waitFor({state:"hidden"});
 }
 assert.ok(await page.locator('[data-shared-border-segment]').count()>0);
 console.log(JSON.stringify({width,height,mobile,navbar,footer,window:first,errors}));
 await page.close();
 }}finally{await browser.close()}}
main().catch(e=>{console.error(e);process.exitCode=1});
