const { chromium, webkit } = require('playwright');
const assert = require('node:assert/strict');
const origin = process.argv[2] || process.env.STAFFAGE_PROBE_ORIGIN || 'http://127.0.0.1:18810';
(async()=>{
 for(const [engine, options] of [[chromium,{channel:'chrome'}],[webkit,{}]]) {
  const browser = await engine.launch({headless:true,...options});
  try { for(const viewport of [{width:320,height:640},{width:1440,height:900}]) {
   const page = await browser.newPage({viewport,hasTouch:viewport.width===320,isMobile:viewport.width===320});
   try {
    await page.goto(`${origin}/#/all?q=walking`,{waitUntil:'domcontentloaded'});
    const trigger=page.getByRole('button',{name:'Actions for Walking Commuter'}).first();
    await trigger.waitFor({timeout:30000}); await trigger.scrollIntoViewIfNeeded();
    const bounds=await trigger.boundingBox(); assert(bounds && bounds.width>=44 && bounds.height>=44, `trigger ${JSON.stringify(bounds)}`);
    const title = page.getByRole('link',{name:/Walking Commuter/}).first();
    const link=await title.boundingBox(); assert(link);
    const intersection=Math.max(0,Math.min(bounds.x+bounds.width,link.x+link.width)-Math.max(bounds.x,link.x))*Math.max(0,Math.min(bounds.y+bounds.height,link.y+link.height)-Math.max(bounds.y,link.y));
    assert.equal(intersection,0,`trigger overlaps title ${JSON.stringify({bounds,link})}`);
    if(viewport.width===320) await trigger.tap(); else { await trigger.focus(); await page.keyboard.press('Shift+F10'); }
    await page.getByRole('menuitem',{name:'Add to playground',exact:true}).click();
    await page.getByText('Walking Commuter was added to the playground.',{exact:true}).waitFor({timeout:30000});
    assert.equal(new URL(page.url()).hash,'#/all?q=walking');
    await page.waitForFunction(()=>document.activeElement?.getAttribute('aria-label')==='Actions for Walking Commuter');
    await page.goto(`${origin}/#/playground/plan`);
    await page.locator('[data-placement]:visible').first().waitFor({timeout:30000});
    console.log(`${engine.name()} ${viewport.width}: 44px target, title clearance, placement, address and focus passed`);
   } finally { await page.close(); }
  } } finally { await browser.close(); }
 }
})().catch(error=>{console.error(error);process.exitCode=1});
