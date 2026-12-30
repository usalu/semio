const { chromium, webkit } = require('playwright');
const assert = require('node:assert/strict');
const origin = process.argv[2] || process.env.STAFFAGE_PROBE_ORIGIN || 'http://127.0.0.1:18810';
const selected = url => process.env.STAFFAGE_HOUSE_CHUNK ? url.includes(process.env.STAFFAGE_HOUSE_CHUNK) : url.includes('staffage-asset:') && url.includes('garden-veranda-house');
(async()=>{
 for(const [engine, options] of [[chromium,{channel:'chrome'}],[webkit,{}]]) {
  const browser=await engine.launch({headless:true,...options});
  const page=await browser.newPage({viewport:{width:320,height:640},hasTouch:true,isMobile:true});
  let release, markSeen; const gate=new Promise(resolve=>{release=resolve}); const seen=new Promise(resolve=>{markSeen=resolve}); const assetRequests=[];
  try {
   await page.route('**/*',async route=>{
    const url=decodeURIComponent(route.request().url());
    if(selected(url)) { assetRequests.push(url); markSeen(); await gate; try { await route.continue(); } catch {} return; }
    await route.continue();
   });
   await page.goto(`${origin}/#/all?q=garden%20veranda`);
   const trigger=page.getByRole('button',{name:'Actions for Garden Veranda House'}).first();
   await trigger.waitFor({timeout:30000}); await trigger.tap();
   await page.getByRole('menuitem',{name:'Add to playground',exact:true}).click();
   await page.getByRole('progressbar',{name:'Loading Garden Veranda House for playground'}).waitFor({timeout:30000});
   await Promise.race([seen, new Promise((_,reject)=>setTimeout(()=>reject(new Error("Selected house request did not start")),15000))]);
   assert.equal(assetRequests.length,1);
   await trigger.locator('xpath=ancestor::li[1]').getByRole('button',{name:'Cancel',exact:true}).click();
   await page.getByText('Adding cancelled.',{exact:true}).waitFor();
   await page.waitForFunction(()=>document.activeElement?.getAttribute('aria-label')==='Actions for Garden Veranda House');
   release();
   await page.waitForTimeout(300);
   assert.equal(await page.getByText('Garden Veranda House was added to the playground.',{exact:true}).count(),0);
   assert.equal(new URL(page.url()).hash,'#/all?q=garden%20veranda');
   await page.goto(`${origin}/#/playground/plan`);
   await page.getByRole('heading',{name:'Playground',exact:true}).first().waitFor({timeout:30000});
   assert.equal(await page.locator('[data-placement]').count(),0);
   console.log(`${engine.name()}: one request for the selected pending house, cancellable progress, no placement and restored focus`);
  } finally { release(); await page.close(); await browser.close(); }
 }
})().catch(error=>{console.error(error);process.exitCode=1});
