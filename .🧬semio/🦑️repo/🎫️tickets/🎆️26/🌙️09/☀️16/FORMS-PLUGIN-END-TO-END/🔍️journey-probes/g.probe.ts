import { Forms, journeyForm, test } from "../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🧰️driver/🟦️.ts";
test.use({ locale: "en-US", viewport: { width: 1440, height: 900 } });
test("follow", async ({ page, context }, info) => {
  test.setTimeout(150_000);
  await context.addInitScript(() => { const Real = BroadcastChannel; (window as any).BroadcastChannel = class extends Real { constructor(name: string) { super(name); this.addEventListener("message", e => console.info("HEARD", name, JSON.stringify((e as MessageEvent).data).slice(0, 200))); } postMessage(m: unknown) { console.info("SAID", this.name, JSON.stringify(m).slice(0, 200)); super.postMessage(m); } }; });
  const author = new Forms(page, "en", info), form = journeyForm("en");
  await author.open();
  await author.restore(form);
  const second = await context.newPage();
  second.on("console", m => console.log("b", m.type(), m.text().slice(0, 300)));
  const other = new Forms(second, "en", info);
  await other.open();
  page.on("console", m => ["error", "warning"].includes(m.type()) && console.log("a", m.type(), m.text().slice(0, 700)));
  console.log("--- take over");
  await second.locator("[data-semio-save-state]").getByRole("button").first().click();
  await page.waitForTimeout(20000);
  console.log("first state", await page.evaluate(() => [...document.querySelectorAll('[data-semio-save-state], [role="alertdialog"], [role="dialog"]')].map(e => (e.getAttribute("data-semio-save-state") ?? "") + " " + e.textContent).join(" | ")));
  second.on("console", m => ["error", "warning"].includes(m.type()) && console.log("b2", m.type(), m.text().slice(0, 700)));
  const state = () => second.evaluate(() => [...document.querySelectorAll('[data-semio-save-state]')].map(e => e.getAttribute("data-semio-save-state") + " " + e.textContent).join(" | "));
  console.log("second after takeover", await state());
  await second.bringToFront();
  await other.select(other.block("pet"));
  await other.property("forms-play-inspector.question.label.control", "Pet B");
  for (const wait of [2000, 8000, 20000]) { await second.waitForTimeout(wait); console.log("second state", wait, await state()); }
  await other.reload();
  await second.waitForTimeout(3000);
  console.log("after reload", await other.block("pet").textContent(), await state());
});
