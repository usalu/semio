const { chromium, devices } = require('playwright');
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const [url, coverage, serverLog] = process.argv.slice(2);
if (!url) throw Error('Usage: node norms-production-smoke.cjs <served-site-url> [all|variant|reuse|eurocode] [site-serve.log]');
const wasm = /\.wasm(?:\.gz\.bin)?(?:[?#]|$)/i;
const overview = (page, heading) => page.locator(`[data-layered-overlay][aria-label="${heading}"]`);
const variants = [
  'din4108', 'din16798', 'din18599',
  'en1990', 'en1991', 'en1992', 'en1993', 'en1994', 'en1995',
  'en1996', 'en1997', 'en1998', 'en1999', 'iso16757', 'vdi3805',
];
async function dismissIntroduction(page, text) {
  const skip = page.getByText(text, { exact: true });
  if (await skip.waitFor({ state: 'visible', timeout: 5000 }).then(() => true, () => false)) await skip.click();
}
(async () => {
  const chrome = process.env.CHROME ? { executablePath: process.env.CHROME } : { channel: 'chrome' };
  const browser = await chromium.launch({ ...chrome, headless: true, args: ['--enable-unsafe-webgpu', '--enable-features=WebAssemblyJSPI'] });
  try {
    if (coverage === 'reuse' || coverage === 'eurocode') {
      const eurocode = coverage === 'eurocode';
      const [first, second] = eurocode ? ['en1994', 'en1995'] : ['vdi3805', 'iso16757'];
      const plugins = eurocode ? ['norm-eurocode-structural', 'norm-eurocode-materials'] : ['norm'];
      const page = await browser.newPage({ locale: 'en-US', viewport: { width: 1440, height: 900 } });
      await page.goto(url, { waitUntil: 'domcontentloaded' });
      await dismissIntroduction(page, 'Skip');
      await page.locator(`[data-layered-card="${first}"] button`).click();
      await page.locator(`[data-layered-pane="${first}"][data-opened] [data-shell-ready]`).first().waitFor({ state: 'attached', timeout: 90000 });
      if (eurocode && serverLog) {
        const earlyRequests = readFileSync(serverLog, 'utf8');
        assert.doesNotMatch(earlyRequests, /GET \S*semio_hub_norm_eurocode_materials_component\.core\d*\.wasm\.gz\.bin/u);
      }
      await page.evaluate(variant => { window.location.hash = variant; }, second);
      await page.locator(`[data-layered-pane="${second}"][data-opened] [data-shell-ready]`).first().waitFor({ state: 'attached', timeout: 90000 });
      if (serverLog) {
        const catalog = await (await page.request.get(new URL('🔌️plugin-modules/🧾️catalog.json', url).href)).json();
        const requests = [...readFileSync(serverLog, 'utf8').matchAll(/"GET (\S+) HTTP/g)].map(([, request]) => decodeURIComponent(new URL(request, url).pathname));
        for (const plugin of plugins) {
          for (const file of catalog.modules.find(module => module.pluginId === plugin).files) {
            assert.equal(requests.filter(path => path === `/🔌️plugin-modules/${file.path}`).length, 1, file.path);
          }
        }
      }
      console.log(`PASS cold ${first} and same-page ${second}`);
      return;
    }
    if (coverage === 'all' || variants.includes(coverage)) {
      for (const variant of coverage === 'all' ? variants : [coverage]) {
        const context = await browser.newContext({ locale: 'en-US', viewport: { width: 1440, height: 900 } });
        const page = await context.newPage();
        const errors = [];
        page.on('pageerror', error => errors.push(error.message));
        page.on('response', response => {
          const path = decodeURIComponent(new URL(response.url()).pathname);
          if (response.status() >= 400 && !(response.status() === 404 && path.endsWith('/🧾️receipt.json'))) errors.push(`${response.status()} ${response.url()}`);
        });
        await page.goto(url, { waitUntil: 'domcontentloaded' });
        await dismissIntroduction(page, 'Skip');
        const start = performance.now();
        await page.locator(`[data-layered-card="${variant}"] button`).click();
        const shell = page.locator(`[data-layered-pane="${variant}"][data-opened] [data-shell-ready]`);
        await shell.first().waitFor({ state: 'attached', timeout: 120000 });
        await page.locator('[data-surface-window-id$="checks"]').first().waitFor({ state: 'attached', timeout: 30000 });
        assert.deepEqual(errors, [], `${variant}: page errors`);
        console.log('PASS default', variant, `${Math.round(performance.now() - start)} ms`);
        await context.close();
      }
      return;
    }
    for (const [locale, heading] of [['en-US', 'Every norm'], ['de-DE', 'Alle Normen']]) {
      const context = await browser.newContext({ locale, viewport: { width: 1200, height: 630 } });
      const page = await context.newPage(), requests = [], errors = [];
      page.on('request', request => requests.push(request.url()));
      page.on('pageerror', error => errors.push(error.message));
      await page.goto(url, { waitUntil: 'domcontentloaded' });
      await dismissIntroduction(page, locale.startsWith('de') ? 'Überspringen' : 'Skip');
      await overview(page, heading).waitFor({ timeout: 30000 });
      assert.equal(await overview(page, heading).locator('[data-layered-card]').count(), 15);
      if (locale === 'de-DE') await page.getByRole('button', { name: /Eurocode 4 öffnen: Verbundtragwerke/ }).waitFor();
      const card = page.getByText('Eurocode 4', { exact: true }).first();
      await card.hover();
      await page.waitForFunction(() => [...document.querySelectorAll('img[src$=".webp"]')].some(image => image.complete && image.naturalWidth > 0));
      assert.equal(requests.filter(u => wasm.test(u)).length, 0, `${locale}: overview fetched wasm`);
      const posters = await page.locator('img[src$=".webp"]').count();
      assert.ok(posters > 0, `${locale}: no previews mounted`);
      assert.deepEqual(errors, [], `${locale}: page errors`);
      console.log('PASS overview', locale, posters);
      await context.close();
    }
    const gated = await browser.newContext({ locale: 'en-US' });
    const incompatible = await gated.newPage(), denied = [];
    incompatible.on('request', request => denied.push(request.url()));
    await incompatible.addInitScript(() => Object.defineProperty(WebAssembly, 'Suspending', { value: undefined }));
    await incompatible.goto(url, { waitUntil: 'domcontentloaded' });
    await incompatible.getByRole('heading', { name: /This browser cannot run semio Norms/ }).waitFor();
    assert.equal(denied.filter(request => wasm.test(request)).length, 0, 'unsupported browser fetched wasm');
    await gated.close();
    console.log('PASS incompatible browser gate');
    const mobile = await browser.newContext({ ...devices['iPhone 13'], locale: 'en-US' });
    const page = await mobile.newPage(), requests = [];
    page.on('request', request => requests.push(request.url()));
    await page.goto(url, { waitUntil: 'domcontentloaded' });
    await dismissIntroduction(page, 'Skip');
    await overview(page, 'Every norm').waitFor({ timeout: 30000 });
    const root = page.locator('[data-layered-overview]');
    const previous = await root.getAttribute('data-layered-resting');
    const cdp = await mobile.newCDPSession(page);
    await cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x: 340, y: 430 }] });
    for (const x of [300, 240, 180, 120, 55]) await cdp.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: [{ x, y: 430 }] });
    await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
    await page.waitForFunction(previous => document.querySelector('[data-layered-overview]')?.getAttribute('data-layered-resting') !== previous, previous);
    assert.equal(requests.filter(u => wasm.test(u)).length, 0, 'mobile swipe fetched wasm');
    console.log('PASS mobile passive swipe');
    await mobile.close();
    const context = await browser.newContext({ locale: 'en-US', viewport: { width: 1200, height: 630 } });
    const boot = await context.newPage(); let held = false;
    await boot.route(wasm, async route => { if (!held) { held = true; await new Promise(resolve => setTimeout(resolve, 8000)); } await route.continue().catch(() => {}); });
    await boot.goto(url, { waitUntil: 'domcontentloaded' });
    await dismissIntroduction(boot, 'Skip');
    await boot.getByText('Eurocode 4', { exact: true }).first().click();
    await boot.getByRole('button', { name: 'Cancel', exact: true }).click({ timeout: 30000 });
    await boot.getByRole('button', { name: 'Try again', exact: true }).click();
    await boot.getByText('Outliner', { exact: true }).first().waitFor({ timeout: 120000 });
    assert.ok(held, 'no wasm request intercepted');
    await boot.getByText('Composite beam (1)', { exact: true }).first().click();
    console.log('PASS explicit boot, cancel, retry and interaction');
    await context.close();
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
