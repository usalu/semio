import { Forms, journeyForm, test } from "../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🧰️driver/🟦️.ts";
test.use({ locale: "en-US", viewport: { width: 1440, height: 900 } });
for (const [index, pause] of [0, 0, 1500].entries()) test(`repeat ${index}`, async ({ page }, info) => {
  const forms = new Forms(page, "en", info), from = Date.now(), log = (...rows: unknown[]) => console.log(((Date.now() - from) / 1000).toFixed(2), ...rows);
  await forms.open();
  await forms.restore(journeyForm("en"));
  await page.evaluate(() => { let last = ""; new MutationObserver(() => { const now = [...document.querySelectorAll("[data-semio-transient-notice]")].map(e => e.textContent).join(" | "); if (now !== last) console.info("NOTICE", last = now); }).observe(document.body, { subtree: true, childList: true, characterData: true }); });
  page.on("console", m => log(m.type(), m.text().slice(0, 700)));
  const file = Buffer.from(JSON.stringify({ schema: "forms.answers", responses: journeyForm("en", {}, 1).responses }));
  for (const turn of [1, 2, 3, 4]) {
    log("--- import", turn);
    await forms.importAnswers(file);
    if (turn === 1) await page.locator("[data-semio-transient-notice]").filter({ hasText: "Import complete" }).waitFor();
    else await page.waitForTimeout(4000);
    await forms.storedResponses();
    await page.waitForTimeout(pause);
  }
});
