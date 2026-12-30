import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { Forms, journeyForm, journeys, repository, test } from "../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🧰️driver/🟦️.ts";
const source = readFileSync(createRequire(join(repository, "package.json")).resolve("axe-core/axe.min.js"), "utf8");
for (const language of ["en"] as const) test.describe(language, () => {
  test.use({ locale: language === "de" ? "de-DE" : "en-US", viewport: { width: 1440, height: 900 } });
  test("label probe", async ({ page }, info) => {
    test.setTimeout(200_000);
    const forms = new Forms(page, language, info);
    const audit = async (at: string) => {
      await page.evaluate(source);
      console.log(at, await page.evaluate(async () => {
        const found = await (window as any).axe.run(document.body, { runOnly: { type: "rule", values: ["label-content-name-mismatch"] } });
        return JSON.stringify(found.violations.flatMap((v: any) => v.nodes.map((n: any) => [n.target.join(" "), n.html.slice(0, 250), (document.querySelector(n.target[0]) as HTMLElement)?.innerText])), null, 1);
      }));
    };
    await forms.open();
    await forms.restore(journeyForm(language));
    await forms.section("appearance", "forms-play-inspector.form.theme.accent.control");
    console.log("HTML", await page.evaluate(() => document.querySelector('[data-ui-node-key="forms-play-inspector.steps"]')!.outerHTML.replace(/class="[^"]*"|style="[^"]*"/g, "")));
    await audit("appearance");
  });
});
