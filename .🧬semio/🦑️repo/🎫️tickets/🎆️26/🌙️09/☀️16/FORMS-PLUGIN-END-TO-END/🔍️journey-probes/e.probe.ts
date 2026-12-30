import { Forms, journeyForm, test } from "../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🧰️driver/🟦️.ts";
test.use({ locale: "en-US", viewport: { width: 1440, height: 900 } });
test("second tab", async ({ page, context }, info) => {
  test.setTimeout(400_000);
  const author = new Forms(page, "en", info), form = journeyForm("en");
  for (const [name, p] of [["a", page]] as const) p.on("console", m => ["error", "warning"].includes(m.type()) && console.log(name, m.type(), m.text().slice(0, 500)));
  await author.open();
  await author.restore(form);
  await page.waitForTimeout(3000);
  const second = await context.newPage();
  second.on("console", m => ["error", "warning", "info", "log"].includes(m.type()) && console.log("b", m.type(), m.text().slice(0, 500)));
  await second.goto("./", { waitUntil: "domcontentloaded" });
  for (const at of [5]) {
    await second.waitForTimeout((at === 5 ? 5 : at === 20 ? 15 : 25) * 1000);
    console.log("after", at, await second.evaluate(() => JSON.stringify({ save: [...document.querySelectorAll("[data-semio-save-state]")].map(e => [e.getAttribute("data-semio-save-state"), e.textContent]), alerts: [...document.querySelectorAll('[role="alert"], [data-semio-transient-notice]')].map(e => e.textContent), surfaces: [...document.querySelectorAll("[data-surface-id]")].map(e => e.getAttribute("data-surface-id")), keys: document.querySelectorAll('[data-ui-node-key^="forms"]').length, text: document.body.innerText.slice(0, 500) })));
    await second.screenshot({ path: info.outputPath(`b-${at}.png`) });
  }
  console.log("KEYS", await second.evaluate(() => [...document.querySelectorAll("[data-ui-node-key]")].map(e => e.getAttribute("data-ui-node-key")).join(" ")));
  console.log("first", await page.evaluate(() => JSON.stringify([...document.querySelectorAll("[data-semio-save-state]")].map(e => [e.getAttribute("data-semio-save-state"), e.textContent]))));
});
