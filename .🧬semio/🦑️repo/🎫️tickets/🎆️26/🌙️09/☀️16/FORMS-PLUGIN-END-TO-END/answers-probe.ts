import { createRequire } from "node:module";
import { join } from "node:path";

const root = join(import.meta.dirname, "../../../../../../..");
const suite = join(root, "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys");
const { chromium } = createRequire(Bun.resolveSync("@playwright/test", join(suite, "🧰️driver")))("playwright");
const { Forms, everyKindForm, journeyForm, journeys } = await import(join(suite, "🧰️driver/🟦️.ts"));
const [origin, language = "en"] = process.argv.slice(2);
const browser = await chromium.launch();
const page = await browser.newPage({ baseURL: origin, locale: language === "de" ? "de-DE" : "en-US", viewport: { width: 1440, height: 900 } });
page.setDefaultTimeout(30_000);
const forms = new Forms(page, language, { annotations: [] });
await page.goto(`${origin}/`, { waitUntil: "domcontentloaded" });
await (forms as any).ready();
const begin = Date.now();
const snapshot = async (name: string) => console.log(name, Date.now() - begin, JSON.stringify(await page.evaluate(() => ({
  views: [...document.querySelectorAll('[data-ui-node-key^="forms-responses.view-"]')].map((e: any) => `${e.getAttribute("data-ui-node-key").slice(21)}:${e.getAttribute("aria-pressed")}:${e.disabled}`),
  rows: [...document.querySelectorAll('[data-ui-node-key="forms-responses"] [role="treeitem"]')].slice(0, 5).map(e => e.textContent?.slice(0, 40)),
  notices: [...document.querySelectorAll("[data-semio-transient-notice]")].map(e => e.textContent),
}))));
try {
  await forms.restore(journeyForm(language, {}, journeys.responses.length));
  await forms.mode("responses");
  await snapshot("first");
  await forms.mode("design");
  await forms.restore(everyKindForm(language));
  const blocks = async (name: string) => console.log(name, Date.now() - begin, JSON.stringify(await forms.blocks.evaluateAll((all: Element[]) => all.map(e => e.getAttribute("data-block-id")).slice(0, 4))), JSON.stringify(await page.locator('[data-ui-node-key^="forms-play-document.transfer"]').allInnerTexts()));
  await blocks("restored");
  await page.waitForTimeout(5000);
  await blocks("later");
  await forms.mode("responses");
  await snapshot("every");
  await forms.view("single");
  for (let turn = 0; turn < 8; turn++) { await snapshot("single"); await page.waitForTimeout(1500); }
  await forms.view("summary");
  await page.waitForTimeout(3000);
  await snapshot("back");
  await forms.mode("design");
  await page.waitForTimeout(2000);
  console.log("design", JSON.stringify(await forms.blocks.evaluateAll((all: Element[]) => all.map(e => e.getAttribute("data-block-id")).slice(0, 4))));
  await page.screenshot({ path: "/private/tmp/claude-501/s/037368078642/scratchpad/kb/design.png" });
} catch (error) { console.log(String(error).slice(0, 800)); }
await browser.close();
