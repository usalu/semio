import { chromium } from 'playwright';
import { APPS } from './apps.mjs';
import { Ctx } from './lib.mjs';
import { writeFile } from 'node:fs/promises';
const out='../🗑️generated/typed-fault-route-1216'; const browser=await chromium.launch({headless:true}); const x=new Ctx({...APPS['3d'],url:'http://127.0.0.1:6103/'},browser,{out,shots:out+'/shots'}); await x.init();
await x.context.addInitScript(()=>{globalThis.__faultEvents=[];globalThis.__faultLog=(phase,call,token,extra)=>{if(token?.operation!==undefined)globalThis.__faultEvents.push({phase,label:call?.label,receiver:token.receiver,op:String(token.operation),generation:String(token.generation),sequence:token.sequence,extra,at:performance.now()})}});
let intercepted=false;
await x.context.route(/typed-result\/[^/?]+\.ts(?:\?|$)/u,async route=>{const path=decodeURIComponent(new URL(route.request().url()).pathname);if(!path.includes('/🔌️PluginRuntime/📬️typed-result/'))return route.fallback();const response=await route.fetch();let s=await response.text();console.log("TYPED_SOURCE_FIRSTFAULT",s.includes("firstFault"));const replace=(a,b)=>{if(!s.includes(a))throw Error('missing '+a);s=s.replace(a,b)};
replace('fault(call, token, message) {','fault(call, token, message) { globalThis.__faultLog?.("fault",call,token,message);');
replace('const page = typedOperationResult(effect);','const page = typedOperationResult(effect); if(page?.lane === TYPED_OPERATION_LANE_FAULT) globalThis.__faultLog?.("accept",call,page.token);');
replace('close(call) {\n    this.live.delete(call);','close(call) {\n    for (const p of this.parked) if(p.call===call) globalThis.__faultLog?.("close-parked",call,{receiver:p.receiver,operation:p.operation},p.message);\n    this.live.delete(call);');
replace('if (page.lane === TYPED_OPERATION_LANE_FAULT) {\n      const message = new TextDecoder().decode(page.payload);','if (page.lane === TYPED_OPERATION_LANE_FAULT) {\n      globalThis.__faultLog?.("consume",call,page.token);\n      const message = new TextDecoder().decode(page.payload);');
intercepted=true;await route.fulfill({response,body:s});});
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
try{await x.boot(180000);if(!intercepted)throw Error('typed-result route not intercepted');await x.openWorkbench().catch(()=>{});await x.panel('Settings',true);await sleep(1500);for(const [l,v] of [['Target Error (%)','1'],['Adaptive Iterations','2']]){const f=x.page.getByRole('spinbutton',{name:l,exact:true}).first();await f.fill(v);await f.press('Enter');}await x.page.locator('[id$="fem3d-play-mesh.adaptive-enabled.control"]').first().click();await sleep(75000);const events=await x.page.evaluate(()=>globalThis.__faultEvents);await writeFile(out+'/events.json',JSON.stringify(events,null,2));console.log(JSON.stringify(events));}finally{await browser.close()}
