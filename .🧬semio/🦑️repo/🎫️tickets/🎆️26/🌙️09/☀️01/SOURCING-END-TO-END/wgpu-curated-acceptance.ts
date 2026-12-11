import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import type { Page } from "playwright";
import { curatedStepper, type CuratedProjectionWindow } from "./wgpu-curated-address.ts";

type Action = { seq: number; action: string; args?: string };

/** 🧺️ Exercises authored React curation counts through WGPU's actual published controls. */
export async function curatedCountAcceptance(page: Page) {
 const tree = async (): Promise<CuratedProjectionWindow[]> => (await page.evaluate(async () => JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility()))).windows;
 const actions = async (): Promise<Action[]> => (await page.evaluate(async () => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()))).actions;
 const find = async (windowPattern: RegExp, id: string, column: string) => curatedStepper(await tree(),windowPattern,id,column);
 const pool=/sourcing.?pool/iu, curated=/sourcing.?curated/iu;
 const locator = async (pattern: RegExp,id:string,column:string) => {const found=await find(pattern,id,column);return page.locator('[data-semio-wgpu-accessibility] [data-node-key]').and(page.locator('[data-window="' + found.window + '"]')).and(page.locator('[data-node-key="' + found.node.key + '"]'));};
 const waitCount = async (pattern: RegExp,id:string,column:string,value:number) => {
  await page.waitForFunction(({pattern,id,column,value})=>{const nodes=[...document.querySelectorAll<HTMLElement>('[data-semio-wgpu-accessibility] [data-node-key]')].filter(n=>new RegExp(pattern,'iu').test(n.dataset.window??'') && n.dataset.nodeKey?.endsWith('.row.' + id + '.' + column + '.stepper'));return nodes.length===1 && nodes[0]?.getAttribute('aria-valuenow')===String(value)}, {pattern:pattern.source,id,column,value},{timeout:20000});
 };
 const set = async (id:string,value:string,expected:number) => {
  const cursor=(await actions()).at(-1)?.seq??0;const box=await locator(pool,id,'curated');await box.focus();await box.fill(value);await box.press('Enter');
  await page.waitForFunction(async ({cursor,id,expected})=>{const d=JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome());return d.actions.some((a:any)=>{if(a.seq<=cursor||a.action!=='curationSetCount'||!a.args)return false;const args=JSON.parse(a.args);return args.objectId===id && Number(args.value)===expected})},{cursor,id,expected},{timeout:20000});
  await waitCount(pool,id,'curated',expected);
 };
 const step = async (id:string,direction:-1|1,expected:number) => {
  const cursor=(await actions()).at(-1)?.seq??0;const {node}=await find(pool,id,'curated');assert.ok(node.rect && node.rect.length===4 && node.rect[2]>8 && node.rect[3]>8,'Stepper center needs complete geometry');const [x,y,w,h]=node.rect;await page.mouse.click(x!+(direction<0?-0.5:1.5)*w!,y!+h!/2);
  await page.waitForFunction(async ({cursor,id,direction})=>{const d=JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome());return d.actions.some((a:any)=>{if(a.seq<=cursor||a.action!=='curationSetCount'||!a.args)return false;const args=JSON.parse(a.args);return args.objectId===id && Number(args.delta)===direction})},{cursor,id,direction},{timeout:20000});await waitCount(pool,id,'curated',expected);
 };
 const keyboardStep = async (id:string,direction:-1|1,expected:number) => {
  const cursor=(await actions()).at(-1)?.seq??0;const box=await locator(pool,id,'curated');await box.focus();await box.press(direction>0?'ArrowUp':'ArrowDown');
  await page.waitForFunction(async ({cursor,id,direction})=>{const d=JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome());return d.actions.some((a:any)=>{if(a.seq<=cursor||a.action!=='curationSetCount'||!a.args)return false;const args=JSON.parse(a.args);return args.objectId===id&&Number(args.delta)===direction})},{cursor,id,direction},{timeout:20000});await waitCount(pool,id,'curated',expected);
 };
 const visibleSet = async (id:string,expected:number) => {
  const cursor=(await actions()).at(-1)?.seq??0;const {node}=await find(pool,id,'curated');assert.ok(node.rect && node.rect.length===4 && node.rect[2]>8 && node.rect[3]>8,'Stepper center needs complete geometry');const [x,y,w,h]=node.rect;const clip={x:x!,y:y!,width:w!,height:h!};await page.mouse.click(x!+w!/2,y!+h!/2);
  await page.waitForFunction(async id=>{if(document.activeElement?.id!=='semio-wgpu-canvas')return false;const d=JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility());return d.windows.filter((w:any)=>/sourcing.?pool/iu.test(w.windowId)).some((w:any)=>w.nodes.some((n:any)=>n.key.endsWith('.row.'+id+'.curated.stepper')&&n.focused===true))},id,{timeout:20000});
  const before=await page.screenshot({clip});await page.keyboard.press('Delete');await page.keyboard.type(String(expected));
  const deadline=Date.now()+10000;let draft=before;while(Date.now()<deadline && draft.equals(before)){await page.waitForTimeout(100);draft=await page.screenshot({clip})}assert.ok(!draft.equals(before),'Visible stepper did not repaint its draft');
  await assertNoAction(id,cursor);await page.keyboard.press('Enter');
  await page.waitForFunction(async ({cursor,id,expected})=>{const d=JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome());return d.actions.some((a:any)=>{if(a.seq<=cursor||a.action!=='curationSetCount'||!a.args)return false;const args=JSON.parse(a.args);return args.objectId===id && Number(args.value)===expected})},{cursor,id,expected},{timeout:20000});await waitCount(pool,id,'curated',expected);
  return {before:createHash('sha256').update(before).digest('hex'),draft:createHash('sha256').update(draft).digest('hex')};
 };
 const assertNoAction = async (id:string,cursor:number) => {
  await page.waitForTimeout(300);const rows=(await actions()).filter(a=>a.seq>cursor && a.action==='curationSetCount' && a.args && JSON.parse(a.args).objectId===id);assert.deepEqual(rows,[],'A refused edit dispatched a count change');
 };
 const boundClick = async (id:string,direction:-1|1,expected:number) => {
  const cursor=(await actions()).at(-1)?.seq??0;const {node}=await find(pool,id,'curated');assert.ok(node.rect && node.rect.length===4 && node.rect[2]>8 && node.rect[3]>8,'Stepper center needs complete geometry');const [x,y,w,h]=node.rect;await page.mouse.click(x!+(direction<0?-0.5:1.5)*w!,y!+h!/2);await assertNoAction(id,cursor);await waitCount(pool,id,'curated',expected);
 };
 const id='beam-kvh-c24';
 await page.waitForFunction(async ()=>{const d=JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility());return d.windows.some((w:any)=>/sourcing.?pool/iu.test(w.windowId)&&w.nodes.some((n:any)=>n.key.endsWith('.row.beam-kvh-c24.curated.stepper')))},null,{timeout:30000});
 if ((await find(pool,id,'curated')).node.valueNow===5) await set(id,'1',1);
 await set(id,'5',5);await waitCount(curated,id,'count',5);
 const rejectedCursor=(await actions()).at(-1)?.seq??0;const rejected=await locator(pool,id,'curated');await rejected.focus();await rejected.fill('-3');await rejected.press('Enter');await assertNoAction(id,rejectedCursor);await waitCount(pool,id,'curated',5);
 await set(id,'99999',60);await waitCount(curated,id,'count',60);await boundClick(id,1,60);await set(id,'5',5);await step(id,-1,4);await waitCount(curated,id,'count',4);await step(id,1,5);await waitCount(curated,id,'count',5);await keyboardStep(id,1,6);await waitCount(curated,id,'count',6);await keyboardStep(id,-1,5);await waitCount(curated,id,'count',5);const visibleDraft=await visibleSet(id,3);await waitCount(curated,id,'count',3);await set(id,'0',0);
 await page.waitForFunction(id=>![...document.querySelectorAll<HTMLElement>('[data-semio-wgpu-accessibility] [data-node-key]')].some(n=>/sourcing.?curated/iu.test(n.dataset.window??'')&&n.dataset.nodeKey?.endsWith('.row.'+id+'.count.stepper')),id,{timeout:20000});
 const zero=await find(pool,id,'curated');assert.equal(zero.node.valueMin,0);assert.equal(zero.node.valueNow,0);assert.equal(zero.node.valueMax,60);await boundClick(id,-1,0);
 await set(id,'2',2);if ((await find(pool,'beam-steel-ipe200','curated')).node.valueNow!==2) await set('beam-steel-ipe200','2',2);
 return {id,typed:[5,60,5,0,2],physicalSteps:[4,5],keyboardSteps:[6,5],visibleDraft,negativeRefused:true,bounds:[0,60],second:'beam-steel-ipe200'};
}
