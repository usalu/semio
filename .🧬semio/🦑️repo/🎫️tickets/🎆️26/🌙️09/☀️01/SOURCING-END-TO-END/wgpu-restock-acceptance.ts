import { strict as assert } from "node:assert";
import type { Browser } from "playwright";

type Hit={controlId:string;windowId?:string;rect:[number,number,number,number]};
type Chrome={hits:Hit[];actions:{seq:number;action:string;args?:string}[]};
export const RESTOCK_KINDS=['beam-glulam-gl24h','beam-kvh-c24','beam-steel-ipe200','beam-steel-hea160','window-casement-100x120','window-fixed-150x150','window-tilt-turn-120x140','slab-concrete-240','slab-clt-160','slab-hollow-core-265'];
export const RESTOCK_WORDS={en:{example:'Example',none:'No example',restock:'Restock From Catalogue'},de:{example:'Beispiel',none:'Kein Beispiel',restock:'Bestand aus Katalog'}} as const;

/** 🏊️ Restocks the authored empty Sourcing example in its own browser context. */
export async function restockAcceptance(browser:Browser,serve:string,language:'en'|'de',faults:string[]) {
 const context=await browser.newContext({locale:language==='de'?'de-DE':'en-US',viewport:{width:1800,height:1100}});
 const page=await context.newPage();
 page.on('pageerror',e=>faults.push('Restock: '+e.message));page.on('console',m=>{if(m.type()==='error')faults.push('Restock: '+m.text())});
 try {
  await page.goto(serve,{waitUntil:'domcontentloaded'});await page.waitForFunction(()=>document.querySelector('[data-semio-os-ready],[data-semio-os-error]'),null,{timeout:240000});assert.equal(await page.locator('[data-semio-os-error]').count(),0);
  await page.waitForFunction(()=>typeof (window as any).semioWgpuIntrospection?.dumpAccessibility==='function',null,{timeout:120000});
  const chrome=async ():Promise<Chrome>=>page.evaluate(async()=>JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()));
  const cursor=async()=> (await chrome()).actions.at(-1)?.seq??0;
  const hit=async (id:string)=>{await page.waitForFunction(async id=>JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()).hits.some((h:Hit)=>h.controlId===id),id,{timeout:30000});const rows=(await chrome()).hits.filter(h=>h.controlId===id);assert.equal(rows.length,1,'Expected one '+id);const [x,y,w,h]=rows[0]!.rect;assert.ok(w>0&&h>0);await page.mouse.click(x+w/2,y+h/2)};
  const press=async (selector:string)=>{const control=page.locator('[data-semio-wgpu-accessibility] '+selector);await control.waitFor({state:'attached',timeout:30000});assert.equal(await control.count(),1,'Expected one '+selector);await control.press('Enter')};
  await page.waitForFunction(async()=>{const d=JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility());return d.windows.some((w:any)=>/sourcing.?pool/iu.test(w.windowId)&&w.nodes.some((n:any)=>n.key.endsWith('.row.beam-kvh-c24.curated.stepper')))},null,{timeout:120000});
  const toggle='framework.window.sourcingPool.engagement.toggle';await hit(toggle);await press('[data-node-key$="action.setActiveExample"]');
  const select=page.getByRole('combobox',{name:RESTOCK_WORDS[language].example,exact:true});await select.waitFor({state:'attached',timeout:30000});assert.equal(await select.count(),1);await select.focus();await select.press('ArrowDown');
  const option=page.getByRole('option',{name:RESTOCK_WORDS[language].none,exact:true});await option.waitFor({state:'attached',timeout:30000});assert.equal(await option.count(),1);await select.press('Home');await select.press('Enter');
  await page.waitForFunction(label=>[...document.querySelectorAll<HTMLElement>('[data-semio-wgpu-accessibility] [role="combobox"]')].some(n=>n.getAttribute('aria-label')===label.example && n.textContent===label.none),RESTOCK_WORDS[language],{timeout:20000});
  const beforeExample=await cursor();await press('[data-node-key$=".action.setActiveExample.execute"]');
  await page.waitForFunction(async seq=>{const d=JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome());return d.actions.some((a:any)=>a.seq>seq&&a.action==='setActiveExample'&&a.args&&JSON.parse(a.args).exampleId==='')},beforeExample,{timeout:30000});
  await hit(toggle);
  const restock=page.getByRole('button',{name:RESTOCK_WORDS[language].restock,exact:true});await restock.waitFor({state:'attached',timeout:30000});assert.equal(await restock.count(),1);
  const snapshot=()=>page.evaluate(async()=>{const d=JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility());const nodes=d.windows.filter((w:any)=>/sourcing.?pool/iu.test(w.windowId)).flatMap((w:any)=>w.nodes);return nodes.filter((n:any)=>n.role==='spinbutton'&&n.key.endsWith('.curated.stepper')).map((n:any)=>({key:n.key,count:n.valueNow}))});
  await page.waitForFunction(async()=>{const d=JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility());const p=d.windows.filter((w:any)=>/sourcing.?pool/iu.test(w.windowId));return p.length===1&&!p[0].nodes.some((n:any)=>n.role==='spinbutton'&&n.key.endsWith('.curated.stepper'))},null,{timeout:30000});
  const empty=await snapshot();assert.deepEqual(empty,[]);const beforeRestock=await cursor();await restock.press('Enter');
  await page.waitForFunction(async seq=>{const d=JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome());return d.actions.some((a:any)=>a.seq>seq&&a.action==='stockFromCatalogue')},beforeRestock,{timeout:30000});
  await page.waitForFunction(async kinds=>{const d=JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility());const p=d.windows.filter((w:any)=>/sourcing.?pool/iu.test(w.windowId));if(p.length!==1)return false;const nodes=p[0].nodes.filter((n:any)=>n.role==='spinbutton'&&n.key.endsWith('.curated.stepper'));return kinds.every((id:string)=>nodes.some((n:any)=>n.key.endsWith('.row.'+id+'.curated.stepper')&&n.valueNow===0))},RESTOCK_KINDS,{timeout:150000});
  const populated=await snapshot();assert.ok(RESTOCK_KINDS.every(id=>populated.some((n:{key:string,count:number})=>n.key.endsWith('.row.'+id+'.curated.stepper')&&n.count===0)));assert.equal(await page.locator('[data-semio-os-error]').count(),0);
  return {example:'',emptyCount:empty.length,contributedKinds:RESTOCK_KINDS,populated};
 } finally {await context.close()}
}
