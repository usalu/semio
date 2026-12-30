const { chromium, firefox, webkit } = require('playwright');
const url = process.argv[2] || 'http://127.0.0.1:18761/';
(async () => {
 for (const [name, engine] of Object.entries({chromium, firefox, webkit})) {
  let browser;
  try { browser = await engine.launch({headless:true, ...(name === 'chromium' ? {channel:'chrome'} : {})}); }
  catch (e) { console.log(JSON.stringify({name, launchError: String(e).split('\n')[0]})); continue; }
  for (const [viewport, size] of Object.entries({desktop:{width:1440,height:900}, mobile:{width:390,height:844}})) {
   const context = await browser.newContext({viewport:size, acceptDownloads:true});
   const page = await context.newPage(); const errors=[]; const failed=[];
   page.on('pageerror', e=>errors.push(String(e))); page.on('requestfailed', r=>failed.push([r.url(),r.failure()?.errorText]));
   const start=Date.now();
   try {
    const response=await page.goto(url,{waitUntil:'domcontentloaded',timeout:60000});
    await page.waitForTimeout(12000);
    if (viewport === 'mobile') { const menu=page.getByRole('button',{name:'Menu'}); if (await menu.isVisible()) await menu.click(); }
    const agave = page.locator('a[href="#/vegetation/agave"]').first(); if (await agave.isVisible()) { await agave.click(); await page.waitForTimeout(3000); }
    const info=await page.evaluate(()=>({title:document.title, text:document.body.innerText.slice(0,3500), links:[...document.querySelectorAll('a')].slice(0,20).map(a=>[a.innerText,a.getAttribute('href')]), buttons:[...document.querySelectorAll('button')].slice(0,40).map(b=>[b.innerText,b.getAttribute('aria-label')]), dimensions:[document.documentElement.scrollWidth,innerWidth], resources:performance.getEntriesByType('resource').length, navigation:performance.getEntriesByType('navigation').map(n=>({dom:n.domContentLoadedEventEnd,load:n.loadEventEnd,transfer:n.transferSize}))}));
    console.log(JSON.stringify({name,viewport,status:response?.status(),elapsed:Date.now()-start, ...info,errors,failed}));
   } catch(e) {console.log(JSON.stringify({name,viewport,error:String(e),errors,failed}));}
   await context.close();
  }
  await browser.close();
 }
})();
