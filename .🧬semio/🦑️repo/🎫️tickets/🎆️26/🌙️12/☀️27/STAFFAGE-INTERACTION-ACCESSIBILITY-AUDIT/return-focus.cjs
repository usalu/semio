const { chromium } = require('playwright');
const assert = require('node:assert/strict');
(async () => {
  const origin = process.env.STAFFAGE_PROBE_ORIGIN || process.argv[2] || 'http://127.0.0.1:18792';
  const browser = await chromium.launch({ channel: 'chrome', headless: true });
  try {
    for (const viewport of [{ width: 1440, height: 900 }, { width: 390, height: 844 }]) {
      const page = await browser.newPage({ viewport });
      try {
        await page.goto(`${origin}/#/all?q=agave`);
        const link = page.locator('a[href="#/vegetation/agave"]:visible').first();
        await link.waitFor();
        await link.focus();
        await page.keyboard.press('Enter');
        await page.waitForURL('**/#/vegetation/agave');
        await page.waitForFunction(() => document.activeElement?.id === 'staffage-main');
        await page.goBack();
        await page.waitForURL('**/#/all?q=agave');
        await page.waitForFunction(() => document.activeElement?.getAttribute('href') === '#/vegetation/agave');
        assert.equal(await page.locator(':focus').getAttribute('href'), '#/vegetation/agave');
        console.log(`Back focus passed ${viewport.width}x${viewport.height}`);
        await page.keyboard.press('Enter');
        await page.waitForURL('**/#/vegetation/agave');
        await page.getByRole('button', { name: 'Up' }).click();
        await page.waitForURL('**/#/vegetation**');
        await page.waitForFunction(() => document.activeElement?.getAttribute('href') === '#/vegetation/agave');
        console.log(`Up focus passed ${viewport.width}x${viewport.height}`);
        await page.keyboard.press('Enter');
        await page.waitForURL('**/#/vegetation/agave');
        await page.evaluate(() => { location.hash = '#/all?q=unlikely-no-such-asset'; });
        await page.waitForURL('**/#/all?q=unlikely-no-such-asset');
        await page.waitForFunction(() => document.activeElement?.id === 'staffage-main');
        await page.waitForFunction(() => !Array.from(document.querySelectorAll('a[href="#/vegetation/agave"]')).some(link => link.getClientRects().length && !link.closest('[inert], [aria-hidden="true"]')));
        assert.equal(await page.locator(':focus').getAttribute('id'), 'staffage-main');
        console.log(`Absent focus passed ${viewport.width}x${viewport.height}`);
        await page.goto(`${origin}/#/all`);
        const results = page.locator('[data-page="all"] [data-staffage-results]:visible').first();
        const last = results.locator('a[data-staffage-preload^="asset:"]').last();
        await last.waitFor();
        await last.scrollIntoViewIfNeeded();
        const href = await last.getAttribute('href');
        await last.focus();
        const before = await results.evaluate(node => node.scrollTop);
        await page.keyboard.press('Enter');
        await page.waitForFunction(path => location.hash === path, href);
        await page.goBack();
        await page.waitForFunction(path => document.activeElement?.getAttribute('href') === path, href);
        const after = await results.evaluate(node => node.scrollTop);
        assert.ok(Math.abs(after - before) <= 150, `scroll changed ${before} → ${after}`);
        console.log(`Scroll restoration passed ${viewport.width}x${viewport.height}`);
      } finally { await page.close(); }
    }
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
