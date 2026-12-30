/** 🔬️ Names what lies over each view switch of the responses window: `repo tools exec bun -- results-cover-probe.ts <origin>`. */
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const suite = join(root, "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys");
const { chromium } = createRequire(join(suite, "🟦️.ts"))("@playwright/test") as typeof import("@playwright/test");
const { Forms } = await import(join(suite, "🧰️driver/🟦️.ts"));
const { journeyForm } = await import(join(suite, "🧰️driver/💾️backup/🟦️.ts"));
const [origin] = process.argv.slice(2);
const browser = await chromium.launch(), context = await browser.newContext({ locale: "en-US", baseURL: origin, viewport: { width: 1440, height: 900 } });
const page = await context.newPage();
const forms = new Forms(page, "en", { annotations: [], attach: async () => {} } as never);
try {
  await forms.open();
  await forms.restore(journeyForm("en", {}, 3));
  await forms.mode("responses");
  for (let turn = 0; turn < 2; turn++) {
    for (const name of ["summary", "table", "single"]) console.log(turn, name, await forms.node(`forms-responses.view-${name}`).evaluate((element: Element) => {
      const box = element.getBoundingClientRect(), hit = document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2);
      return element.contains(hit) ? "clear" : `${getComputedStyle(element).pointerEvents} disabled=${element.hasAttribute("disabled")} ancestor=${hit?.contains(element)} ${element.outerHTML.slice(0, 900)}`;
    }));
    await page.waitForTimeout(500);
  }
} finally {
  await browser.close();
}
