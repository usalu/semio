// 🚪️ A step for session.ts: does the component open, draw one wall and stay alive?
await driver.boot(); await driver.arm("w"); await driver.enter("0, 0"); await driver.enter("5<0"); await driver.idle(); await page.waitForTimeout(5000);
log("windows", await page.locator('[data-surface-id^="window:"]').count(), "walls", (await driver.counts()).wall); log("page errors", errors.length, consoleLines.filter((line) => /panic|actor-poll\.terminal|stale before commit|cold quote|boot/iu.test(line)).slice(0, 5)); await shot("opens");
