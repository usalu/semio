import { Forms, journeyForm, test } from "../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🧰️driver/🟦️.ts";
test.use({ locale: "de-DE", viewport: { width: 1440, height: 900 } });
for (const n of [1, 2, 3, 4]) test("probe " + n, async ({ page }, info) => {
  test.setTimeout(200_000);
  const forms = new Forms(page, "de", info);
  await forms.open();
  await forms.restore(journeyForm("de"));
  await page.evaluate(() => {
    const log: [string, number][] = ((window as any).log = []);
    addEventListener("pointerup", () => log.push(["pointerup", performance.now()]), true);
    new MutationObserver(records => { for (const r of records) for (const node of r.addedNodes) if (node instanceof Element && node.matches('[data-slot="panel"][data-panel-visible="true"]')) log.push(["panel", performance.now()]); }).observe(document.body, { subtree: true, childList: true });
  });
  await forms.select(forms.builder.locator('[data-step-id="animal"]'));
  await page.waitForTimeout(3000);
  console.log(await page.evaluate(() => { const log = (window as any).log as [string, number][]; const up = log.find(e => e[0] === "pointerup")![1]; return JSON.stringify(log.map(e => [e[0], Math.round(e[1] - up)])); }));
});
