const { chromium, webkit } = require('playwright');
const assert = require('node:assert/strict');
const origin=process.argv[2] || process.env.STAFFAGE_PROBE_ORIGIN || 'http://127.0.0.1:18820';
(async()=>{
 for(const [engine, options] of [[chromium,{channel:'chrome'}],[webkit,{}]]) {
  const browser=await engine.launch({headless:true,...options});
  try { for(const width of [390,768,1440]) {
   const page=await browser.newPage({viewport:{width,height:900},hasTouch:width<1000,isMobile:width<1000});
   try {
    await page.goto(`${origin}/#/playground/plan?p=city-car~2`);
    await page.getByRole('button',{name:'Use the linked composition'}).click();
    const actor=page.locator('[data-placement="url-0"]:visible').first(); await actor.click();
    await page.getByRole('button',{name:'Add waypoint',exact:true}).click();
    await page.getByRole('link',{name:'3D',exact:true}).click();
    await page.waitForFunction(()=>document.querySelector('[data-model-playground]')?.getAttribute('data-state')==='ready',null,{timeout:90000});
    const handle=page.locator('[data-model-waypoint="0"]:visible').first(); await handle.waitFor({timeout:30000});
    const rect=await handle.boundingBox(); assert(rect && rect.width>=44 && rect.height>=44);
    const before=Number(await page.getByLabel('Waypoint 1 X').inputValue());
    await handle.focus(); await page.keyboard.press('ArrowRight');
    const after=Number(await page.getByLabel('Waypoint 1 X').inputValue()); assert(after>before);
    await page.keyboard.press('Shift+F10');
    await page.getByRole('menuitem',{name:'Remove waypoint'}).click();
    await handle.waitFor({state:'detached'});
    await page.getByRole('link',{name:'Floor plan',exact:true}).click();
    assert.equal(await page.locator('[data-waypoint]:visible').count(),0);
    console.log(`${engine.name()} ${width}: projected target, keyboard edit, removal and plan round trip`);
   } finally { await page.close(); }
  } } finally { await browser.close(); }
 }
})().catch(error=>{console.error(error);process.exitCode=1});
