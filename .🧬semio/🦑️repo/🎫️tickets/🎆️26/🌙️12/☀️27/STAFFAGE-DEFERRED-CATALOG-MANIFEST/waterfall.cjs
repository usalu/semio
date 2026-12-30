const { chromium } = require('playwright');
(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true });
  const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
  const session = await page.context().newCDPSession(page);
  await session.send('Network.enable');
  await session.send('Network.emulateNetworkConditions', { offline: false, latency: 150, downloadThroughput: 200000, uploadThroughput: 100000 });
  await session.send('Emulation.setCPUThrottlingRate', { rate: 4 });
  const started = Date.now();
  const requests = [];
  page.on('request', request => { if (request.url().endsWith('.js')) requests.push({ name: decodeURIComponent(request.url().split('/').pop()), startMs: Date.now() - started }); });
  page.on('response', response => { const name = decodeURIComponent(response.url().split('/').pop()); const match = requests.find(entry => entry.name === name); if (match) match.responseMs = Date.now() - started; });
  await page.goto(`${process.env.STAFFAGE_PROBE_ORIGIN || 'http://127.0.0.1:18785'}/#/humans/walking-commuter`);
  await page.waitForFunction(() => document.title.toLowerCase().includes('walking commuter'));
  await page.waitForTimeout(5000);
  for (const request of requests) console.log(JSON.stringify(request));
  await browser.close();
})().catch(error => { console.error(error); process.exitCode = 1; });
