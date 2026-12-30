const { chromium } = require('playwright');
(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true });
  const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Network.enable');
  await cdp.send('Network.emulateNetworkConditions', { offline: false, latency: 150, downloadThroughput: 200000, uploadThroughput: 100000 });
  await cdp.send('Emulation.setCPUThrottlingRate', { rate: 4 });
  await cdp.send('Profiler.enable');
  await cdp.send('Profiler.setSamplingInterval', { interval: 1000 });
  await cdp.send('Profiler.start');
  await page.goto(`${process.argv[2] || 'http://127.0.0.1:18786'}/#/humans/walking-commuter`, { waitUntil: 'commit' });
  await page.locator('[aria-controls="asset-export"]:visible').first().waitFor({ timeout: 90000 });
  const performance = await page.evaluate(() => ({ ready: performance.now(), resources: performance.getEntriesByType('resource').filter(entry => entry.name.endsWith('.js')).map(entry => ({ name: decodeURIComponent(entry.name.split('/').pop()), start: Math.round(entry.startTime), end: Math.round(entry.responseEnd), encoded: entry.encodedBodySize })) }));
  const { profile } = await cdp.send('Profiler.stop');
  const nodes = new Map(profile.nodes.map(node => [node.id, node]));
  const totals = new Map();
  for (let i = 0; i < (profile.samples || []).length; i++) {
    const node = nodes.get(profile.samples[i]);
    const name = `${node.callFrame.functionName || '(anonymous)'} @ ${decodeURIComponent(node.callFrame.url).split('/').pop()}:${node.callFrame.lineNumber + 1}:${node.callFrame.columnNumber + 1}`;
    totals.set(name, (totals.get(name) || 0) + profile.timeDeltas[i] / 1000);
  }
  console.log(JSON.stringify({ readyMs: Math.round(performance.ready), resources: performance.resources, sampledSelfMs: [...totals].sort((a,b) => b[1] - a[1]).slice(0,20) }, null, 2));
  await browser.close();
})().catch(error => { console.error(error); process.exitCode = 1; });
