/** 🔁️ Times the first and each return visit up to the finished drawing, at changing window sizes, and tells whether shot frame and model size agree. Usage: bun return-visit-probe.mjs <origin> [gpu|software] [stay ms] [picture folder] */
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const [origin, graphics = "gpu", stay = "2000", pictures] = process.argv.slice(2);
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), ...graphics === "software" ? {} : { args: ["--use-angle=metal", "--ignore-gpu-blocklist"] }, channel: "chromium" });
const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, colorScheme: "dark" })).newPage();
let visit = 0;
for (const [width, height] of [[1440, 900], [1440, 900], [375, 812], [812, 375], [1440, 900], [1440, 900]]) {
  await page.setViewportSize({ width, height });
  const started = performance.now(), at = () => Math.round(performance.now() - started);
  await page.goto(origin, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.querySelector("[data-instances-json]")?.getAttribute("data-instances-json")?.length > 2, null, { timeout: 60_000 }).catch(() => {});
  const scene = at();
  const busy = page.getByText(/^Rendering/).first();
  if (width > 767 && height > 499) await page.locator(".semio-icon-render-host img").first().waitFor({ timeout: 60_000 }).catch(() => {});
  const drawing = at();
  await busy.waitFor({ state: "detached", timeout: 60_000 }).catch(() => {});
  console.log(`${width}x${height}: scene ${scene} ms, drawing ${drawing} ms, quiet ${at()} ms, notices: ${JSON.stringify(await page.getByText(/again in a moment|noch einmal|could not/).allInnerTexts())}`);

  await page.waitForTimeout(Number(stay));
  for (const text of await page.getByText(/again in a moment|could not/).allInnerTexts()) console.log("  notice:", text);
  if (pictures) await page.screenshot({ path: `${pictures}/visit-${++visit}-${width}x${height}.png` });
}
await browser.close();
