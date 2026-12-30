const { chromium } = require('playwright');
const assert = require('node:assert/strict');
(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, locale: 'en-US' });
    page.setDefaultTimeout(45000);
    const params = new URLSearchParams({len: '10', dep: '8', tl: '12', p: 'walking-commuter~1~clip.walk-cycle~~~~~~12~~~~5,0'});
    await page.goto(`http://127.0.0.1:18781/#/playground/plan?${params}`);
    const english = page.getByRole('button', {name:'English', exact:true}); if (await english.isVisible().catch(() => false)) await english.click();
    await page.getByRole('button', {name:'Use the linked composition'}).click();
    await page.locator('[data-placement]').first().click();
    const add = page.getByRole('button', {name:'Add clip phase'});
    await add.waitFor(); await page.waitForFunction(() => [...document.querySelectorAll('button')].some((b) => b.textContent.includes('Add clip phase') && !b.disabled));
    await add.click(); await add.click();
    const markers = page.locator('[data-phase-boundary]'); assert.equal(await markers.count(), 2);
    assert.deepEqual(await markers.evaluateAll((items) => items.map((item) => item.getAttribute('aria-valuenow'))), ['25', '50']);
    await markers.first().focus(); await page.keyboard.press('ArrowRight');
    assert.equal(await markers.first().getAttribute('aria-valuenow'), '26');
    const box = await markers.first().boundingBox(); await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2); await page.mouse.down(); await page.mouse.move(box.x + box.width / 2 + 20, box.y + box.height / 2, {steps: 4}); await page.mouse.up();
    await page.waitForFunction(() => ![...document.querySelectorAll('[data-phase-boundary]')].some((item) => item.getAttribute('aria-valuenow') === '26'));
    const after = await markers.evaluateAll((items) => items.map((item) => Number(item.getAttribute('aria-valuenow')))); assert.ok(!after.includes(26));
    console.log('Chromium phase add, keyboard and pointer: passed');
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
