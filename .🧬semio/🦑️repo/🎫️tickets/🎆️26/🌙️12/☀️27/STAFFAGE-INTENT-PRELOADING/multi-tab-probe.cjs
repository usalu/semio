/** 🗂️ Exercises persistence when tabs save separate preferences before either receives a storage event. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

(async () => {
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  const context = await browser.newContext({ locale: "en-US" });
  try {
    await context.addInitScript(() => {
      const write = Storage.prototype.setItem;
      const deferred = [];
      window.flushStaffageWrites = () => {
        for (const [storage, key, value] of deferred.splice(0)) write.call(storage, key, value);
      };
      Storage.prototype.setItem = function (key, value) {
        if (window.delayStaffageWrites && key === "semio.staffage.v1") deferred.push([this, key, value]);
        else write.call(this, key, value);
      };
    });
    const first = await context.newPage();
    const second = await context.newPage();
    await Promise.all([
      first.goto(new URL("#/humans/walking-commuter", process.argv[2]).href),
      second.goto(new URL("#/humans/cyclist", process.argv[2]).href),
    ]);
    const firstFavorite = first.getByRole("button", { name: /Add Walking Commuter to favorites/i });
    const secondFavorite = second.getByRole("button", { name: /Add Cyclist to favorites/i });
    await Promise.all([firstFavorite.waitFor(), secondFavorite.waitFor()]);
    await Promise.all([first, second].map((page) => page.evaluate(() => { window.delayStaffageWrites = true; })));
    await Promise.all([firstFavorite.click(), secondFavorite.click()]);
    await first.evaluate(() => window.flushStaffageWrites());
    await second.evaluate(() => window.flushStaffageWrites());
    await Promise.all([first.reload(), second.reload()]);
    await Promise.all([
      first.getByRole("button", { name: /(?:Add|Remove) Walking Commuter (?:to|from) favorites/i }).waitFor(),
      second.getByRole("button", { name: /(?:Add|Remove) Cyclist (?:to|from) favorites/i }).waitFor(),
    ]);
    const kept = {
      commuter: await first.getByRole("button", { name: /Remove Walking Commuter from favorites/i }).isVisible(),
      cyclist: await second.getByRole("button", { name: /Remove Cyclist from favorites/i }).isVisible(),
    };
    console.log(JSON.stringify(kept));
    assert.deepEqual(kept, { commuter: true, cyclist: true });
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
