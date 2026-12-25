const fs = await import('node:fs');
state.sheet = async (files, out, height = 620) => {
  const context = await browser.newContext({ viewport: { width: 1600, height: 900 } }); const sheet = await context.newPage();
  await sheet.setContent(`<body style="margin:0;background:#666;display:flex;flex-wrap:wrap;gap:8px;align-items:flex-start;font:14px sans-serif;color:#fff">${files.map((f) => `<figure style="margin:0"><figcaption>${f.split('pictures/')[1]}</figcaption><img style="height:${height}px;display:block" src="data:image/png;base64,${fs.readFileSync(f).toString('base64')}"></figure>`).join('')}`);
  await sheet.screenshot({ path: out, fullPage: true }); await context.close();
};
