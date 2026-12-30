const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const origin = process.env.STAFFAGE_PROBE_ORIGIN || process.argv[2] || 'http://127.0.0.1:18794';
(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true });
  try {
    for (const saveData of [false, true]) {
      const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: 'de-DE' });
      await page.addInitScript(flag => Object.defineProperty(navigator, 'connection', { configurable: true, value: { saveData: flag } }), saveData);
      const requests = [];
      page.on('request', request => requests.push(decodeURIComponent(request.url())));
      const manifest = () => requests.filter(url => url.includes('staffage-document:') && url.includes('🗂️catalog/🔣️.json'));
      const documents = () => requests.filter(url => url.includes('📚️catalog/📦️documents/'));
      await page.goto(`${origin}/#/`);
      const humans = page.getByRole('link', { name: 'Menschen' });
      await humans.waitFor();
      await page.waitForTimeout(600);
      assert.equal(manifest().length, 0, 'cold overview fetched manifest');
      assert.equal(documents().length, 0, 'cold overview fetched asset index');
      await humans.focus();
      if (saveData) {
        await page.waitForTimeout(400);
        assert.equal(manifest().length, 0, 'Data Saver allowed speculation');
        await humans.click();
      }
      await page.waitForFunction(() => location.hash === '#/humans' || document.querySelector('[data-page="overview"]'));
      await page.waitForTimeout(1200);
      assert.ok(manifest().length > 0, 'manifest did not load on intent or navigation');
      console.log(`Phone overview and ${saveData ? 'Data Saver navigation' : 'keyboard intent'} passed`);
      await page.close();
    }
    const direct = await browser.newPage({ viewport: { width: 390, height: 844 } });
    const requests = [];
    direct.on('request', request => requests.push(decodeURIComponent(request.url())));
    await direct.goto(`${origin}/#/humans/walking-commuter`);
    await direct.waitForFunction(() => document.title.toLowerCase().includes('walking commuter'));
    assert.ok(requests.some(url => url.includes('staffage-document:') && url.includes('🗂️catalog/🔣️.json')));
    console.log('Direct asset startup passed');
    await direct.close();
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
