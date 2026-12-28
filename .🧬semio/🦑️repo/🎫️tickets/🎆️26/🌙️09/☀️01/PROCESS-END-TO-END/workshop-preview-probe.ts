import { chromium } from "playwright";
import { resolve,sep } from "node:path";
import { realpath } from "node:fs/promises";
const root=await realpath("/Users/ueli/Documents/process.semio-tech.com");
const server=Bun.serve({hostname:"127.0.0.1",port:0,async fetch(req){const url=new URL(req.url);const path=resolve(root,"."+decodeURIComponent(url.pathname==="/"?"/index.html":url.pathname));const real=await realpath(path).catch(()=>null);return real?.startsWith(root+sep)?new Response(Bun.file(real)):new Response(null,{status:404});}});
const browser=await chromium.launch({channel:"chrome",args:["--use-angle=swiftshader","--enable-unsafe-swiftshader"]});
try{
 const page=await browser.newPage({locale:"en-US",viewport:{width:1280,height:800}});
 page.on("pageerror",e=>console.log("PAGEERROR",e.message));
 await page.goto(server.url.href,{waitUntil:"domcontentloaded"});await page.waitForFunction(()=>document.documentElement.hasAttribute("data-semio-os-ready"),null,{timeout:90000});await page.getByRole("tabpanel",{name:"Workpiece",exact:true}).waitFor({timeout:90000});
 const workshop=page.getByRole("tab",{name:"Workshop",exact:true}).or(page.getByRole("button",{name:"Workshop",exact:true})).filter({visible:true}).first();if(!await workshop.isVisible())await page.getByRole("button",{name:"Artifact",exact:true}).click();await workshop.click();
 const row=page.locator('[role="treeitem"][id$="/machine:saw"]');await row.waitFor({timeout:15000});console.log("MACHINE",await row.evaluate(e=>e.outerHTML));await row.locator('[data-slot="tree-label"]').click();
 await page.waitForTimeout(3000); console.log("AFTER-SELECT",JSON.stringify({selected:await row.getAttribute("aria-selected"),body:(await page.locator("body").innerText()).slice(0,3500)}));
 const cut=page.getByText('Cut',{exact:true}).filter({visible:true}); console.log('CUTS',await cut.count()); console.log('CUT-DOM',JSON.stringify(await cut.evaluateAll(es=>es.map(e=>e.parentElement?.outerHTML.slice(0,2000))))); await cut.first().click(); await page.waitForTimeout(1000);console.log('EXPANDED',await page.locator('body').innerText());const kerf=page.getByRole('spinbutton',{name:'Kerf (mm)'}); await kerf.fill('60');await kerf.press('Enter');await page.waitForTimeout(3000); console.log('AFTER-EDIT',await page.locator('body').innerText());console.log('INPUTS',JSON.stringify(await page.locator('input').evaluateAll(xs=>xs.map(e=>({outer:e.outerHTML,value:(e as HTMLInputElement).value})) )));
}finally{await browser.close();server.stop();}
