// 🖼️ A step for session.ts: is an edit made in the first picture of the Family House kept? (1223e: opening-first-picture)
const at = globalThis.at ?? "http://127.0.0.1:6320", started = Date.now();
await page.goto(`${at}/?example=house`, { waitUntil: "domcontentloaded", timeout: 120000 });
await driver.surface("plan").waitFor({ state: "visible", timeout: 90000 }); log("plan visible s", (Date.now() - started) / 1000);
await driver.arm("w"); await driver.enter("30, 30"); await driver.enter("4<0"); log("typed s", (Date.now() - started) / 1000); await driver.idle(); await shot("first-picture-typed");
await page.waitForTimeout(60000); const walls = (await driver.counts()).wall; log("walls after complete", walls); await driver.undo(1); log("walls after one undo", (await driver.counts()).wall, "page errors", errors.length); await shot("first-picture-done");
