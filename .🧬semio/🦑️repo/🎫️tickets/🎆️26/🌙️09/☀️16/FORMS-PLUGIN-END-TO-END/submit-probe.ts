/** 🔬️ Answers one question right after loading it, submits and reports whether the thank-you page and the response appear: `repo tools exec bun -- submit-probe.ts <origin> [turns] [pause ms]`. */
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const suite = join(root, "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys");
const { chromium } = createRequire(join(suite, "🟦️.ts"))("@playwright/test") as typeof import("@playwright/test");
const { Forms } = await import(join(suite, "🧰️driver/🟦️.ts"));
const { backup } = await import(join(suite, "🧰️driver/💾️backup/🟦️.ts"));
const [origin, turns = "3", pause = "0"] = process.argv.slice(2);
const browser = await chromium.launch();
for (let turn = 0; turn < Number(turns); turn++) {
  const context = await browser.newContext({ locale: "en-US", baseURL: origin, viewport: { width: 1440, height: 900 } }), page = await context.newPage(), started = Date.now();
  const log = (text: string) => console.log(`${turn} ${((Date.now() - started) / 1000).toFixed(2)}s ${text}`);
  page.on("console", message => { if (message.type() !== "debug" || /submit|try|forms/i.test(message.text())) log(`console.${message.type()} ${message.text().slice(0, 500)}`); });
  const forms = new Forms(page, "en", { annotations: [], attach: async () => {} } as never);
  await forms.open();
  let question = "site";
  if (process.env.SUBMIT_PROBE === "built") {
    await forms.clearSteps();
    await forms.property("forms-play-inspector.title.control", "Built");
    question = await forms.addQuestion(await forms.addStep(), "text");
  } else await forms.restore(backup("submit-probe", "Probe", { steps: [{ id: "page", title: "Page", blocks: [{ id: "site", kind: "url", label: "Address", required: true }] }] }));
  await forms.mode("fill");
  if (await forms.node("forms-try.start").count()) await forms.press("start");
  if (process.env.SUBMIT_PROBE === "invalid") for (const invalid of ["https://[broken]", "https://example.com:70000"]) {
    await forms.write(question, invalid);
    await forms.press("submit");
    await forms.answer(question).and(page.locator('[aria-invalid="true"]')).waitFor();
  }
  await forms.write(question, process.env.SUBMIT_PROBE === "built" ? "Ada" : "https://bücher.de/path");
  await page.waitForTimeout(Number(pause));
  await forms.press("submit");
  if (process.env.SUBMIT_PROBE_LEAVE) { log(`stored at once: ${(await forms.storedResponses()).length}`); await page.waitForTimeout(6000); log(`stored later: ${(await forms.storedResponses()).length}`); await forms.mode("fill"); }
  await page.waitForTimeout(4000);
  log(`shown: ${(await forms.respondent.innerText()).replace(/\n+/g, " | ").slice(0, 200)}`);
  log(`stored: ${(await forms.storedResponses()).length}`);
  await context.close();
}
await browser.close();
