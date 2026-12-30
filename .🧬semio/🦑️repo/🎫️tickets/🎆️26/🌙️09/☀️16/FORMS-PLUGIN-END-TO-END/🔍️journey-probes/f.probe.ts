import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { backup, Forms, journeyForm, journeys, repository, test } from "../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🧰️driver/🟦️.ts";
const source = readFileSync(createRequire(join(repository, "package.json")).resolve("axe-core/axe.min.js"), "utf8");
test.use({ locale: "en-US", viewport: { width: 1440, height: 900 } });
test("responses rows", async ({ page }, info) => {
  test.setTimeout(200_000);
  const forms = new Forms(page, "en", info);
  await forms.open();
  await forms.restore(journeyForm("en", {}, journeys.responses.length));
  await forms.mode("responses");
  await forms.view("table");
  await page.evaluate(source);
  console.log("AXE", await page.evaluate(async () => {
    const found = await (window as any).axe.run(document.body, { runOnly: { type: "rule", values: ["label-content-name-mismatch"] } });
    return JSON.stringify(found.violations.flatMap((v: any) => v.nodes.slice(0, 2).map((n: any) => [n.target.join(" "), document.querySelector(n.target[0])!.outerHTML.replace(/class="[^"]*"/g, "").slice(0, 1800)])));
  }));
});
test("third choice", async ({ page }, info) => {
  test.setTimeout(200_000);
  await page.setViewportSize({ width: 1440, height: 2600 });
  const forms = new Forms(page, "en", info);
  const options = ["a", "b", "c"].map(value => ({ value, label: `Entry ${value}` }));
  await forms.open();
  await forms.restore(backup("movable", "Order", { steps: [{ id: "page", title: "Order", blocks: [{ id: "drink", kind: "single", label: "Order 1", appearance: "buttons", options }] }] }));
  await forms.select(forms.block("drink"));
  const rows = () => page.evaluate(() => [...document.querySelectorAll('[data-slot="panel"][data-panel-visible="true"] [data-ui-node-key], [data-slot="panel"][data-panel-visible="true"] [data-slot*="spacer"]')].map(e => (e.getAttribute("data-ui-node-key") ?? e.getAttribute("data-slot") + ":" + Math.round(e.getBoundingClientRect().height)).replace("forms-play-inspector.", "")).filter(k => !/control|question\./.test(k)).join(" "));
  await page.waitForTimeout(2000);
  console.log("ROWS selected", await rows());
  await forms.expand("forms-play-inspector.option.a");
  await page.waitForTimeout(3000);
  console.log("ROWS a expanded", await rows());
  await forms.expand("forms-play-inspector.option.c");
  for (const wait of [200, 3000, 6000]) { await page.waitForTimeout(wait); console.log("ROWS c expanded", wait, await rows()); }
});
