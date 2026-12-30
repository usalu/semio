const { chromium, webkit } = require('playwright');
(async () => {
  const origin = process.argv[2] || 'http://127.0.0.1:18830';
  const name = process.argv[3] || 'chromium';
  const browser = await (name === 'webkit' ? webkit.launch({ headless: true }) : chromium.launch({ channel: 'chrome', headless: true }));
  const context = await browser.newContext({ viewport: { width: 390, height: 844 }, locale: 'en-US' });
  try {
    const a = await context.newPage();
    await a.goto(origin + '/#/playground/plan');
    await a.getByRole('searchbox', { name: 'Search assets' }).fill('Walking Commuter');
    await a.getByRole('button', { name: /^Walking Commuter\b/ }).first().click();
    await a.waitForTimeout(500);
    const b = await context.newPage();
    await b.goto(origin + '/#/playground/plan');
    await b.getByRole('button', { name: /^Walking Commuter, ahead/ }).first().waitFor();
    await b.getByRole('searchbox', { name: 'Search assets' }).fill('Labrador Dog');
    await b.getByRole('button', { name: /^Labrador Dog\b/ }).first().click();
    await a.getByRole('button', { name: /^Labrador Dog, ahead/ }).first().waitFor();
    const undo = a.getByRole('button', { name: 'Undo', exact: true });
    if (await undo.isEnabled()) await undo.click();
    else await a.getByText('Undo and redo are unavailable because the playground changed since this edit.').waitFor();
    await a.waitForTimeout(1000);
    const labels = await a.locator('[data-placement]:visible').evaluateAll(nodes => nodes.map(node => node.getAttribute('aria-label')));
    console.log(JSON.stringify({ engine: name, afterUndo: labels, remotePlacementPreserved: labels.some(label => label?.startsWith('Labrador Dog')) }));
    if (!labels.some(label => label?.startsWith('Labrador Dog'))) process.exitCode = 1;
  } finally { await context.close(); await browser.close(); }
})().catch(error => { console.error(error); process.exit(1); });
