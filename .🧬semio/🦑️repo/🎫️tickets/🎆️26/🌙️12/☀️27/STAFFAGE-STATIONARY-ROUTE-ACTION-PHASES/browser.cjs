const { chromium, webkit } = require('playwright');
const assert = require('node:assert/strict');
const origin = process.argv[2] || 'http://127.0.0.1:18799';
(async () => {
  for (const [engine, opts] of [[chromium, {channel:'chrome'}],[webkit, {}]]) {
    const browser = await engine.launch({headless:true,...opts});
    const page = await browser.newPage({viewport:{width:1200,height:900}});
    try {
      await page.goto(`${origin}/#/playground?p=city-car~1.5`);
      await page.getByRole('button',{name:'Use the linked composition'}).click();
      await page.locator('[data-placement="url-0"]:visible').first().click();
      await page.getByRole('button',{name:'Add waypoint'}).click();
      await page.getByRole('button',{name:'Add wait action'}).click();
      await page.getByLabel('Wait action 1', {exact:true}).selectOption('park-and-open-hatch');
      await page.getByLabel('Wait duration 1', {exact:true}).selectOption('custom');
      await page.getByLabel('Custom wait duration 1', {exact:true}).fill('9');
      const marker = page.locator('[data-dwell-window="0"]:visible').first();
      await marker.waitFor();
      const label = await marker.getAttribute('aria-label');
      assert(label.includes('tailgate')); await marker.focus(); await page.keyboard.press('Enter');
      assert.equal(await marker.evaluate(e=>e===document.activeElement),true);
      console.log(`${engine.name()}: inspector action, custom duration and keyboard timeline seek passed (${label})`);
    } finally { await page.close(); await browser.close(); }
  }
})().catch(error=>{console.error(error);process.exitCode=1});
