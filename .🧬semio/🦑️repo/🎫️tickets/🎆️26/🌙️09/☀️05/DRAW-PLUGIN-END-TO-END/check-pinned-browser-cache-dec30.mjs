import path from 'node:path';
process.env.PLAYWRIGHT_BROWSERS_PATH = path.resolve('.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright');
const { chromium, webkit } = await import('playwright');
for (const [name, engine, options] of [['chromium', chromium, { channel: 'chromium', args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--enable-unsafe-webgpu'] }], ['chromium-headless-shell', chromium, {}], ['webkit', webkit, {}]]) {
  const browser = await engine.launch(options);
  try {
    const page = await browser.newPage();
    await page.setContent('<title>Browser preflight</title><p>ready</p>');
    if (await page.locator('p').textContent() !== 'ready') throw new Error(name + ' DOM smoke failed');
    console.log(JSON.stringify({name, version: browser.version(), title: await page.title()}));
  } finally { await browser.close(); }
}
