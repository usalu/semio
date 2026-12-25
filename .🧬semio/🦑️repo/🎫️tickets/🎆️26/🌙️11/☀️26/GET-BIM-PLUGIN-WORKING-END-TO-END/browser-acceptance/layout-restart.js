// 🪟️ A step for session.ts: finding 60, does a restart keep the window layout the author arranged? Resizes the plan, moves the 3D window below it, crashes, compares. Needs inject-trap.py applied to the served copy.
await driver.boot(); await driver.arm("w"); await driver.enter("0, 0"); await driver.enter("5<0"); await driver.idle(); await page.waitForTimeout(3000);
const boxes = () => page.evaluate(() => Object.fromEntries([...document.querySelectorAll('[data-surface-id^="window:"]')].map((element) => { const box = element.getBoundingClientRect(); return [element.getAttribute("data-surface-id"), [box.left, box.top, box.width, box.height].map(Math.round)]; })));
const plan = await driver.surface("plan").boundingBox();
await page.mouse.move(plan.x + plan.width + 1, plan.y + plan.height / 2); await page.mouse.down(); await page.mouse.move(plan.x + plan.width + 160, plan.y + plan.height / 2, { steps: 8 }); await page.mouse.up(); await page.waitForTimeout(1000);
const tab = await driver.tab("world").boundingBox(), wide = await driver.surface("plan").boundingBox();
await page.mouse.move(tab.x + tab.width / 2, tab.y + tab.height / 2); await page.mouse.down(); await page.mouse.move(wide.x + wide.width / 2, wide.y + wide.height * 0.9, { steps: 12 }); await page.mouse.up(); await page.waitForTimeout(2000);
const before = await boxes(); await shot("layout-before");
await page.evaluate(() => { if (!window.__semioPatched) { window.__semioPatched = true; const post = Worker.prototype.postMessage; Worker.prototype.postMessage = function (message, ...rest) { if (window.__crash > 0 && message?.kind === "turn") { window.__crash -= 1; message = { ...message, semioInjectTrap: true }; } return post.call(this, message, ...rest); }; } window.__crash = 1; });
const surface = await driver.surface("plan").boundingBox(); await page.mouse.move(surface.x + surface.width * 0.4, surface.y + surface.height * 0.4); await page.waitForTimeout(300); await page.mouse.move(surface.x + surface.width * 0.6, surface.y + surface.height * 0.5, { steps: 8 });
await page.waitForTimeout(20000);
const after = await boxes(); await shot("layout-after");
const moved = [...new Set([...Object.keys(before), ...Object.keys(after)])].filter((id) => !before[id] || !after[id] || before[id].some((value, index) => Math.abs(value - after[id][index]) > 4));
log(moved.length === 0 ? "layout kept" : "LAYOUT CHANGED", { before, after });
