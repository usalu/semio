// 🚑️ A step for session.ts: does the editor survive a guest trap? Needs inject-trap.py applied to the served copy. Set `globalThis.how` to "hover", "drag" or "wheel", `globalThis.where` to "plan" or "world", `globalThis.fresh` to false for the start document.
const where = globalThis.where ?? "plan", how = globalThis.how ?? "hover";
if (globalThis.fresh ?? true) await driver.boot();
await driver.arm("w"); await driver.enter("0, 0"); await driver.enter("5<0"); await driver.idle(); await page.waitForTimeout(5000);
const before = (await driver.counts()).wall; consoleLines.length = 0;
await page.evaluate(() => { if (!window.__semioPatched) { window.__semioPatched = true; const post = Worker.prototype.postMessage; Worker.prototype.postMessage = function (message, ...rest) { if (window.__crash > 0 && message?.kind === "turn") { window.__crash -= 1; message = { ...message, semioInjectTrap: true }; } return post.call(this, message, ...rest); }; } window.__crash = 1; });
const box = await driver.surface(where).boundingBox(); await page.mouse.move(box.x + box.width * 0.4, box.y + box.height * 0.4);
if (how === "drag") await page.mouse.down();
await page.waitForTimeout(300); if (how === "wheel") await page.mouse.wheel(0, 120); else await page.mouse.move(box.x + box.width * 0.6, box.y + box.height * 0.5, { steps: 8 });
if (how === "drag") await page.mouse.up();
await page.waitForTimeout(20000);
const surfaces = await page.locator('[data-surface-id^="window:"]').count();
log(where, how, "walls before", before, "windows after", surfaces);
if (surfaces > 0) { await driver.arm("w"); await driver.enter("0, 2"); await driver.enter("4<0"); await driver.idle(); await page.waitForTimeout(3000); log("walls after a new one", (await driver.counts()).wall); }
log(consoleLines.filter((line) => /PluginRuntime: (guest|plugin)|listener threw|could not/u.test(line)).map((line) => line.slice(0, 200)));
await shot(`recovery-${where}-${how}`);
