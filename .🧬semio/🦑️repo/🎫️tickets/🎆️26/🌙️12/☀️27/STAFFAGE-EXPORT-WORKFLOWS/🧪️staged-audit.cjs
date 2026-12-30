const { chromium } = require('playwright');

(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: 1200, height: 900 } });
    await page.goto('http://127.0.0.1:18773/#/playground/3d', { waitUntil: 'domcontentloaded' });
    await page.getByText('Scene settings').first().waitFor({ timeout: 30000 });
    await page.getByLabel('Format', { exact: true }).selectOption('fbx');
    const model = { motion: await page.getByLabel('Motion', { exact: true }).count(), text: (await page.locator('body').innerText()).slice(0, 1200) };
    await page.goto('http://127.0.0.1:18773/#/playground/plan', { waitUntil: 'domcontentloaded' });
    await page.getByText('Export with options', { exact: true }).click();
    const planar = await page.getByLabel('Format', { exact: true }).locator('option').allTextContents();
    await page.goto('http://127.0.0.1:18773/#/humans/walking-commuter', { waitUntil: 'domcontentloaded' });
    await page.getByText('Walking Commuter', { exact: true }).first().waitFor({ timeout: 30000 });
    await page.getByRole('button', { name: 'Export', exact: true }).first().click();
    await page.locator('[data-format="glb"]').first().waitFor({ timeout: 30000 });
    const asset = await page.locator('[data-format]').evaluateAll((cards) => cards.map((card) => ({ format: card.getAttribute('data-format'), state: card.getAttribute('data-state'), controls: [...card.querySelectorAll('select,input')].map((element) => element.getAttribute('aria-label')) })));
    process.stdout.write(JSON.stringify({ model, planar, asset }));
  } finally { await browser.close(); }
})().catch((error) => { process.stderr.write(String(error)); process.exitCode = 1; });
