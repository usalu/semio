import { chromium } from 'playwright';
import { APPS } from './apps.mjs';
import { Ctx } from './lib.mjs';
const expected='48d5eff73d61f29e2380b57035020dc91055212a49175b982ad4f703b4645273';
const receipt=async()=> (await (await fetch('http://127.0.0.1:6097/🔌️plugin-modules/🏗️fem/🧾️receipt.json')).json()).wasmSha256;
if(await receipt()!==expected) throw Error('digest changed');
const browser=await chromium.launch({headless:true});
try {
 const x=new Ctx({...APPS['2d'],url:'http://127.0.0.1:6097/'},browser,{out:'../🗑️generated/play-attribution-1216',shots:'../🗑️generated/play-attribution-1216/shots'}); await x.init(); await x.boot(180000); await x.panel('Results',true);
 const p=x.page.locator('[id$="-play-results.transport.play"]').first();
 const baseline=await x.hash(x.app.resultsClip);
 await x.page.evaluate(()=>{window.__playtiming={t:0,pressed:null,caption:null};document.addEventListener('pointerup',()=>{let z=window.__playtiming;z.t=performance.now();const btn=document.querySelector('[id$="-play-results.transport.play"]');const initial=btn?.getAttribute('aria-pressed');const obs=new MutationObserver(()=>{if(!z.pressed&&btn?.getAttribute('aria-pressed')!==initial)z.pressed=performance.now()-z.t;if(!z.caption&&document.body.innerText.includes('▶'))z.caption=performance.now()-z.t});obs.observe(document.body,{subtree:true,attributes:true,childList:true,characterData:true});setTimeout(()=>obs.disconnect(),6000)},{once:true,capture:true});});
 const t=Date.now(); await p.click(); let change=-1; while(Date.now()-t<6000){if(await x.hash(x.app.resultsClip)!==baseline){change=Date.now()-t;break;}}
 const timing=await x.page.evaluate(()=>window.__playtiming); console.log(JSON.stringify({timing,resultsScreenshotChangedMs:change,digestAfter:await receipt()})); await p.click();
} finally {await browser.close()}
