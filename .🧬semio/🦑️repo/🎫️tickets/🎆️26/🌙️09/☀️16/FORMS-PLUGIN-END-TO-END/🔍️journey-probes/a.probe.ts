import { Forms, journeys, journeyForm, test } from "../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🧰️driver/🟦️.ts";
test.use({ locale: "de-DE" });
for (const n of [1, 2, 3]) test("probe " + n, async ({ page }, info) => {
  test.setTimeout(200_000);
  const forms = new Forms(page, "de", info), form = journeyForm("de");
  await forms.open();
  await forms.restore(form);
  await forms.select(forms.builder.locator('[data-step-id="animal"]'));
  await page.evaluate(() => {
    const log: string[] = ((window as any).log = []);
    const at = () => performance.now().toFixed(0);
    for (const type of ["pointerdown", "pointerup", "click", "dragstart"]) addEventListener(type, e => { const t = e.target as Element; log.push(at() + " " + type + " " + (t.closest("[id]")?.id ?? t.tagName)); }, true);
    new MutationObserver(records => { for (const r of records) { const t = r.target as Element; if (r.type === "attributes" && r.attributeName === "data-panel-visible") log.push(at() + " attr " + t.getAttribute("data-anchor") + " " + t.getAttribute("data-panel-visible")); for (const node of [...r.addedNodes, ...r.removedNodes]) if (node instanceof Element && node.matches('[data-slot="panel"]')) log.push(at() + ([...r.addedNodes].includes(node) ? " add " : " remove ") + node.getAttribute("data-anchor") + " " + node.getAttribute("data-panel-visible")); } }).observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-panel-visible"] });
  });
  const id = journeys.panels.inspection;
  console.log("matches", await page.evaluate(id => [...document.querySelectorAll('[id="' + id + '"]')].map(e => e.outerHTML.slice(0, 300)), id));
  await forms.scope.locator('[id="' + id + '"]').first().click();
  await page.waitForTimeout(4000);
  console.log(await page.evaluate(() => (window as any).log.join("\n")), "width", await page.evaluate(() => innerWidth));
});
