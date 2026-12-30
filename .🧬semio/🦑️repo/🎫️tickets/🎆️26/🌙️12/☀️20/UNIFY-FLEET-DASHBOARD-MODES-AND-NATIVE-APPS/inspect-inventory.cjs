const {chromium}=require('playwright');
const fs=require('node:fs'),path=require('node:path');
const assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch({channel:'chrome'});
 try {
 const page=await browser.newPage({viewport:{width:1512,height:945},locale:'en'});
 const errors=[];
 page.on('pageerror',err=>errors.push(err.message));
 await page.goto('http://127.0.0.1:7820/');
 await page.evaluate(key=>sessionStorage.setItem('fleet-token',key),fs.readFileSync('.cache/dashboard/access','utf8').trim());
 await page.reload();
 await page.locator('[data-chart-plot]').waitFor({timeout:20000});
 await page.locator('[data-chart-plot]').press('ArrowLeft');
 await page.locator('.telemetry-tooltip:visible').waitFor();
 await page.locator('[data-view="topology"]').click();
 await page.locator('[data-mode="force"]').click();
 await page.locator('.force-node').first().waitFor();
 await page.waitForTimeout(1700);
 await page.waitForFunction(()=> {
   const boxes = Array.from(document.querySelectorAll('.force-node rect'),el=>el.getBoundingClientRect());
   return boxes.length && !boxes.some((a,i)=>boxes.slice(i+1).some(b=>a.left<b.right && a.right>b.left && a.top<b.bottom && a.bottom>b.top));
 }, null, {timeout:5000});
 console.log('graph',await page.locator('.force-node').count(),await page.locator('.force-map .force-edge').count());
 await page.locator('[data-view="aiAccounts"]').click();
 await page.locator('meter').first().waitFor();
 console.log('account rows',await page.locator('tbody tr').count());
 await page.locator('[data-sort=email]').click();
 const local = page.locator('[data-grid=aiAccounts] tbody tr').filter({has:page.locator('meter')}).filter({has:page.locator('td[data-column=email]',{hasText:/@/})}).first();
 await local.locator('[data-account]').click({timeout:8000});
 await page.locator('#account-panel[open] meter').first().waitFor({timeout:5000});
 await page.locator('#account-panel header button').click();
 await page.locator('#more-filters').click();
 await page.locator('[data-filter=provider]').selectOption('codex');
 await page.locator('[data-filter=usage]').selectOption('in');
 await page.setViewportSize({width:390,height:844});
 assert.deepEqual(errors,[]);
 }finally{await browser.close()}
})().catch(err=>{console.error("Live inspection failed");process.exitCode=1});
