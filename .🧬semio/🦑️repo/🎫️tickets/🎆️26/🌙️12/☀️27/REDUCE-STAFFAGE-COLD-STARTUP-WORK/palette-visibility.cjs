/** 🔭️ Checks which palette previews load through real browser intersection and scrolling. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

(async () => {
  const [origin, engine = "chromium"] = process.argv.slice(2);
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, locale: "en-US" });
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(new URL("#/playground/plan", origin).href);
    const pane = page.getByRole("region", { name: "Assets" });
    const rows = pane.getByRole("listitem");
    await rows.last().waitFor();
    const pending = row => row.locator('[aria-busy="true"]');
    await pending(rows.first()).waitFor({ state: "detached" });
    assert.equal(await pending(rows.last()).count(), 1);
    await pane.evaluate(element => { element.scrollTop = element.scrollHeight; });
    await pending(rows.last()).waitFor({ state: "detached" });
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ engine, rows: await rows.count(), deferredLastPreview: true }));
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
