const { chromium } = require('playwright');
(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true });
  const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
  const requested = [];
  page.on('request', request => requested.push(decodeURIComponent(request.url())));
  await page.goto(process.env.STAFFAGE_PROBE_ORIGIN || 'http://127.0.0.1:18793/');
  await page.waitForSelector('main');
  await page.waitForTimeout(3000);
  const validator = requested.filter(url => url.includes('📚️catalog/🔬️validation'));
  if (validator.length) throw Error(`Cold overview loaded the strict validator: ${validator}`);
  console.log(`Cold overview: ${requested.length} requests, catalog validation boundary not requested`);
  await browser.close();
})().catch(error => { console.error(error); process.exitCode = 1; });
