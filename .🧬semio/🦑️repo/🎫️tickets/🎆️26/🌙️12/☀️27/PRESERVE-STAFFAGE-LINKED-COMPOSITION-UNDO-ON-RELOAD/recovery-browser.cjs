const { chromium, webkit } = require('playwright');
const assert = require('node:assert/strict');
(async () => {
  const origin = process.argv[2] || 'http://127.0.0.1:18830';
  const width = Number(process.argv[3] || 390);
  for (const [name, engine] of Object.entries({ chromium, webkit })) {
    const browser = await engine.launch({ headless: true, ...(name === 'chromium' ? { channel: 'chrome' } : {}) });
    try {
      const page = await browser.newPage({ viewport: { width, height: 844 }, locale: 'en-US' });
      await page.goto(`${origin}/#/playground/plan`);
      await page.getByRole('searchbox', { name: 'Search assets' }).fill('Walking Commuter');
      await page.getByRole('button', { name: /^Walking Commuter\b/ }).first().click();
      await page.goto(`${origin}/#/playground/plan?p=cyclist~1.5`);
      await page.getByRole('button', { name: 'Use the linked composition' }).click();
      await page.getByRole('button', { name: 'Remove all', exact: true }).click();
      await page.getByRole('button', { name: 'Undo', exact: true }).click();
      await page.waitForFunction(() => [...document.querySelectorAll('[data-placement]')].some(el => /Cyclist/.test(el.getAttribute('aria-label') || '')));
      await page.getByRole('button', { name: 'Undo', exact: true }).click();
      await page.waitForFunction(() => [...document.querySelectorAll('[data-placement]')].some(el => /Walking Commuter/.test(el.getAttribute('aria-label') || '')));
      await page.getByRole('button', { name: 'Redo', exact: true }).click();
      await page.waitForFunction(() => [...document.querySelectorAll('[data-placement]')].some(el => /Cyclist/.test(el.getAttribute('aria-label') || '')));
      await page.getByRole('button', { name: 'Redo', exact: true }).click();
      await page.waitForFunction(() => !document.querySelector('[data-placement]'));
      await page.getByRole('button', { name: 'Undo', exact: true }).click();
      await page.waitForFunction(() => [...document.querySelectorAll('[data-placement]')].some(el => /Cyclist/.test(el.getAttribute('aria-label') || '')));
      await page.waitForTimeout(500);
      await page.reload();
      const undo = page.getByRole('button', { name: 'Undo', exact: true });
      await undo.waitFor();
      await page.waitForFunction(() => [...document.querySelectorAll('button')].some(b => b.textContent.trim() === 'Undo' && !b.disabled));
      await undo.click();
      await page.waitForFunction(() => [...document.querySelectorAll('[data-placement]')].some(el => /Walking Commuter/.test(el.getAttribute('aria-label') || '')));
      await page.getByRole('button', { name: 'Redo', exact: true }).click();
      await page.waitForFunction(() => [...document.querySelectorAll('[data-placement]')].some(el => /Cyclist/.test(el.getAttribute('aria-label') || '')));
      await page.getByRole('button', { name: 'Remove all', exact: true }).click();
      await page.waitForTimeout(500);
      await page.reload();
      const recover = page.getByRole('button', { name: 'Replace current composition', exact: true });
      await recover.waitFor();
      const box = await recover.boundingBox();
      assert(box && box.x >= 0 && box.x + box.width <= width, 'Recovery action must fit the viewport');
      await recover.click();
      await page.waitForFunction(() => [...document.querySelectorAll('[data-placement]')].some(el => /Walking Commuter/.test(el.getAttribute('aria-label') || '')));
      await page.getByRole('button', { name: 'Redo', exact: true }).click();
      await page.waitForFunction(() => !document.querySelector('[data-placement]'));
      console.log(`${name}: reload Undo/Redo and explicitly replacing an edited scene passed`);
    } finally { await browser.close(); }
  }
})().catch(error => { console.error(error); process.exit(1); });
