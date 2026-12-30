// 🧫️ EN 1997 geotechnical category on the served site, each sequence on a fresh page: node site-en1997-category-probe.mjs <url>
const { chromium } = await import("playwright");
const url = process.argv[2] ?? "http://127.0.0.1:8794";
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu"] });
for (const steps of [["3"], ["6"], ["4"], ["6", "3"], ["6", "undo", "3"], ["3", "undo", "1"]]) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1600 }, locale: "en-US" }), page = await context.newPage(), said = [];
  page.on("console", message => { if (/refus|Invariant|panic|fail/i.test(message.text()) && !/beforeunload/.test(message.text())) said.push(message.text().slice(0, 170)); });
  await page.goto(`${url}/#en1997`);
  await page.locator("[role=treeitem]").first().waitFor({ timeout: 60000 });
  await page.waitForTimeout(5000);
  const field = page.locator('[id$="field.geotechnicalCategory"] input').first();
  const rows = page.locator('[data-surface-window-id$="-outliner"] [role=treeitem]');
  for (let i = 0; !(await field.count()) && i < 12; i++) { await rows.nth(i).click().catch(() => {}); await page.waitForTimeout(2000); }
  console.log(`== ${steps.join(", ")} (held ${await field.inputValue().catch(() => "no field")})`);
  for (const step of steps) {
    if (step === "undo") { await field.evaluate(input => input.blur()); await page.keyboard.press("Meta+z"); }
    else { await field.fill(step).catch(error => console.log(error.message.split("\n")[0])); await field.press("Enter").catch(() => {}); }
    await page.waitForTimeout(5000);
    const state = await page.evaluate(() => [...document.querySelectorAll("[role=alert], [role=status], [data-notice-code]")].map(e => e.textContent.trim()).filter(Boolean).slice(-3));
    const dead = await page.evaluate(() => document.body.innerText.match(/no longer updating.{0,60}|not responding.{0,60}|could not be drawn.{0,80}/)?.[0]);
    console.log(`${step}: field ${await field.inputValue().catch(() => "gone")}${dead ? ` DEAD ${dead}` : ""} notices ${JSON.stringify(state).slice(0, 300)}`);
    for (const line of said.splice(0).slice(0, 3)) console.log("   ", line);
  }
  await context.close();
}
await browser.close();
