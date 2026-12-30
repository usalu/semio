const { chromium } = require('playwright');
const assert = require('node:assert/strict');
(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true });
  const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
  let release;
  const gate = new Promise(resolve => { release = resolve; });
  let held = false;
  await page.route(url => decodeURIComponent(url.href).includes('staffage-document:') && decodeURIComponent(url.href).includes('🗂️catalog/🔣️.json'), async route => { held = true; await gate; await route.continue(); });
  const asset = page.waitForRequest(request => decodeURIComponent(request.url()).includes('staffage-asset:') && decodeURIComponent(request.url()).includes('city-bicycle'), { timeout: 15000 });
  try {
    await page.goto('http://127.0.0.1:18796/#/vehicles/city-bicycle', { waitUntil: 'domcontentloaded' });
    await asset;
    assert.equal(held, true, 'manifest request was not held');
    console.log('Direct asset requested while manifest response was held');
    release();
    await page.waitForFunction(() => document.title.toLowerCase().includes('bicycle'));
    console.log('Asset title resolved after manifest');
  } finally { release(); await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
