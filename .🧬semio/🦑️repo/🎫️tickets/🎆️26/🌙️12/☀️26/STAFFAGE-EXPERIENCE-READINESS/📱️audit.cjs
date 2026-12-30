const { chromium } = require(process.cwd() + '/node_modules/playwright');
(async () => {
  const browser = await chromium.launch({headless:true});
  const page = await browser.newPage({viewport:{width:375,height:667},deviceScaleFactor:1,hasTouch:true,isMobile:true});
  for (const route of ['#/playground','#/humans/walking-commuter']) {
    await page.goto('http://localhost:18761/' + route);
    await page.waitForTimeout(3000);
    console.log(route, await page.title(), (await page.locator('body').innerText()).slice(0,2000));
    console.log('horizontal',await page.evaluate(() => [document.documentElement.scrollWidth,innerWidth]));
    console.log('small targets',await page.locator('button:visible, a:visible, select:visible, summary:visible').evaluateAll(nodes => nodes.map(e => {const r=e.getBoundingClientRect();return {text:e.getAttribute('aria-label')||e.textContent?.trim().slice(0,40),w:Math.round(r.width),h:Math.round(r.height)};}).filter(r=>r.w<44||r.h<44).slice(0,40)));
  }
  await browser.close();
})().catch(e=>{console.error(e);process.exit(1)});
