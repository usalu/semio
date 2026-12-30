import {chromium} from 'playwright';
import {scene,servedSiteIdentity} from './🐍️journey-lib.mjs';
const base='http://127.0.0.1:6083/';
const identity=await servedSiteIdentity(base);console.log(JSON.stringify({kind:'site',identity}));
const browser=await chromium.launch({headless:true,args:['--enable-unsafe-webgpu','--ignore-gpu-blocklist',...(process.platform==='darwin'?['--use-angle=metal']:[])]});
const context=await browser.newContext({viewport:{width:1440,height:900},locale:'en-US'});
try{
 for(const role of ['viewer','editor']){
  const page=await context.newPage(),faults=[];page.on('pageerror',e=>faults.push('pageerror: '+String(e).slice(0,400)));page.on('console',m=>{if(m.type()==='error')faults.push('console: '+m.text().slice(0,400))});page.on('response',r=>{if(r.status()>=400)faults.push('http '+r.status()+' '+r.url().slice(0,300))});
  try{await page.goto(base+'?role='+role,{waitUntil:'domcontentloaded',timeout:45000});await page.waitForFunction(()=>document.querySelector('[data-semio-os-ready], [data-semio-os-shell-error], [data-semio-window-fault], [data-slot="shell-locale-picker"]'),null,{timeout:60000}).catch(()=>{});await page.waitForTimeout(3000);
   const state=await page.evaluate(()=>({url:location.href,title:document.title,ready:!!document.querySelector('[data-semio-os-ready]'),faults:[...document.querySelectorAll('[data-semio-os-shell-error],[data-semio-window-fault],[data-fault]')].map(e=>e.textContent?.trim().slice(0,400)),picker:!!document.querySelector('[data-slot="shell-locale-picker"]'),surfaces:[...document.querySelectorAll('[data-surface-id]')].map(e=>({id:e.getAttribute('data-surface-id'),role:e.getAttribute('role'),name:e.getAttribute('aria-label')})),buttons:[...document.querySelectorAll('button')].map(e=>({label:e.getAttribute('aria-label'),title:e.title,text:e.innerText?.trim().slice(0,100),disabled:e.disabled})).slice(0,70),body:document.body.innerText.slice(0,2500)}));
   const windows=state.surfaces.filter(x=>x.id?.startsWith('window:'));const details=[];for(const surface of windows){const selector='[data-surface-id='+JSON.stringify(surface.id)+']';const data=await scene(page,selector).catch(()=>null);if(data)details.push({surface:surface.id,documentId:data.document?.id,title:data.document?.title,blockCount:data.document?.blocks?.length,blockIds:data.document?.blocks?.slice(0,10).map(b=>b.id),sceneBytes:data.bytes})}
   console.log(JSON.stringify({kind:'observation',role,state,details,faults}));
  }catch(error){console.log(JSON.stringify({kind:'error',role,error:String(error),faults}))}
  await page.close();
 }
}finally{await context.close();await browser.close()}
