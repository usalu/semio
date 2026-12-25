// 🧩️ A step for session.ts: does drawing stay answerable while rooms and regions are derived? (1223e: regions-turns)
await driver.boot(); await page.evaluate(() => { window.__long = []; new PerformanceObserver((list) => { for (const entry of list.getEntries()) window.__long.push(Math.round(entry.duration)); }).observe({ entryTypes: ["longtask"] }); });
await driver.arm("w"); const started = Date.now();
for (const [x, y] of [[0, 0], [8, 0], [8, 6], [0, 6], [0, 0]]) await driver.enter(`${x}, ${y}`);
await driver.idle(); await driver.arm("w"); for (const x of [2, 4, 6]) { await driver.enter(`${x}, 0`); await driver.enter(`${x}, 6`); await page.keyboard.press("Escape"); await driver.arm("w"); }
await driver.idle(); log("drawn s", (Date.now() - started) / 1000, "walls", (await driver.counts()).wall, "long tasks ms", await page.evaluate(() => window.__long.filter((ms) => ms > 200))); await shot("regions-drawing");
