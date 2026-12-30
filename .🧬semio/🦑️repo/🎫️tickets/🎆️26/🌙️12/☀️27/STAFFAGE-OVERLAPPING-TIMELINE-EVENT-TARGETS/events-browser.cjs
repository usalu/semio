const { chromium, webkit } = require('playwright');
const assert = require('node:assert/strict');
const origin=process.argv[2]||process.env.STAFFAGE_PROBE_ORIGIN||'http://127.0.0.1:18830';
(async()=>{for(const [engine, options] of [[chromium,{channel:'chrome'}],[webkit,{}]]){const browser=await engine.launch({headless:true,...options});try{for(const width of [320,768,1440]){const page=await browser.newPage({viewport:{width,height:900},hasTouch:width<1000,isMobile:width<1000});try{
 await page.goto(`${origin}/#/humans/walking-commuter`);
 const a=page.getByRole('button',{name:'Right toe-off, contact off, 0.150 s'}), b=page.getByRole('button',{name:'Left foot flat, contact on, 0.150 s'});
 await a.waitFor({timeout:30000}); await a.scrollIntoViewIfNeeded();
 await page.waitForFunction(()=>{const list=[...document.querySelectorAll('[data-row="events"] [data-event]')];return list.length>0&&list.every((x,i)=>list.slice(i+1).every(y=>{const a=x.getBoundingClientRect(),b=y.getBoundingClientRect();return Math.min(a.right,b.right)-Math.max(a.left,b.left)<=0.01||Math.min(a.bottom,b.bottom)-Math.max(a.top,b.top)<=0.01;}));},null,{timeout:10000});
 for(const marker of [a,b]) {
  await marker.scrollIntoViewIfNeeded(); const rect=await marker.boundingBox(); assert(rect); if(width<1000) assert(rect.width>=44&&rect.height>=44);
  if(width<1000) await marker.tap(); else await marker.click();
  const slider=page.getByRole('slider',{name:'Clip timeline'}); await page.waitForFunction(()=>Math.abs(Number(document.querySelector('input[aria-label="Clip timeline"]')?.value)-.15)<.03, null, {timeout:10000}); assert(Math.abs(Number(await slider.inputValue())-.15)<.03);
  await marker.focus(); assert.equal(await marker.evaluate(e=>document.activeElement===e),true);
  await page.keyboard.press('Enter'); assert.equal(await marker.evaluate(e=>document.activeElement===e),true);
 }
 if(width===1440) {
  await page.setViewportSize({width:320,height:900});
  await page.waitForFunction(()=>{const list=[...document.querySelectorAll('[data-row="events"] [data-event]')];return list.length>0&&list.every((x,i)=>list.slice(i+1).every(y=>{const a=x.getBoundingClientRect(),b=y.getBoundingClientRect();return Math.min(a.right,b.right)-Math.max(a.left,b.left)<=0.01||Math.min(a.bottom,b.bottom)-Math.max(a.top,b.top)<=0.01;}));},null,{timeout:10000});
 }
 console.log(`${engine.name()} ${width}: distinct non-overlapping targets, touch/keyboard identity and seek passed`);
}finally{await page.close()}}}finally{await browser.close()}}})().catch(error=>{console.error(error);process.exitCode=1});
