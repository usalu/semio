// 🧊️ A step for session.ts: finding 26, do Family House and Office Building appear in 3D? Takes a picture of each.
for (const example of ["house", "office"]) {
  consoleLines.length = 0; const started = Date.now();
  await page.goto(`${globalThis.at ?? "http://127.0.0.1:6320"}/?example=${example}`, { waitUntil: "domcontentloaded", timeout: 60000 });
  await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 120000 });
  await driver.surface("world").waitFor({ state: "visible", timeout: 90000 }); await page.waitForTimeout(8000);
  log(example, "seconds", (Date.now() - started) / 1000, consoleLines.filter((line) => /Credits|could not be drawn|SURFACE_RECONCILE|guest-panic|actor-poll/u.test(line)).slice(0, 4));
  await page.screenshot({ path: `${globalThis.dir}/three-d-${example}.png`, timeout: 60000 });
}
