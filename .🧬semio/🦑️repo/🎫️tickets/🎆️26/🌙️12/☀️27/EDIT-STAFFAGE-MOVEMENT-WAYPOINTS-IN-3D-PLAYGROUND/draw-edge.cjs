const { chromium, webkit }=require('playwright');
const assert=require('node:assert/strict');
const origin=process.argv[2]||process.env.STAFFAGE_PROBE_ORIGIN||'http://127.0.0.1:18820';
(async()=>{for(const [engine, options] of [[chromium,{channel:'chrome'}],[webkit,{}]]){const browser=await engine.launch({headless:true,...options});try{const page=await browser.newPage({viewport:{width:1200,height:900}});try{
 await page.goto(`${origin}/#/playground/plan?p=city-car~2`); await page.getByRole('button',{name:'Use the linked composition'}).click();
 await page.locator('[data-placement="url-0"]:visible').first().click(); await page.getByRole('link',{name:'3D',exact:true}).click();
 await page.waitForFunction(()=>document.querySelector('[data-model-playground]')?.getAttribute('data-state')==='ready',null,{timeout:90000});
 const front=page.locator('[data-preset="front"]'); await front.click(); await page.waitForFunction(()=>document.querySelector('[data-preset="front"]')?.getAttribute('aria-pressed')==='true');
 await page.getByRole('button',{name:'Placement actions',exact:true}).click(); await page.getByRole('menuitem',{name:'Draw path',exact:true}).click();
 const surface=page.getByRole('group',{name:'Draw path on 3D ground'}); await surface.scrollIntoViewIfNeeded(); const rect=await surface.boundingBox(); assert(rect);
 await surface.click({position:{x:rect.width/2,y:rect.height/2}});
 const warning=page.getByText('Ground unavailable. Change the camera or use arrow keys.',{exact:true}); await warning.waitFor(); assert.equal(await warning.isVisible(),true);
 assert.equal(await page.getByLabel('Waypoint 1 X').count(),0);
 console.log(`${engine.name()}: edge-on ground warning visible, no waypoint added`);
}finally{await page.close()}}finally{await browser.close()}}})().catch(error=>{console.error(error);process.exitCode=1});
