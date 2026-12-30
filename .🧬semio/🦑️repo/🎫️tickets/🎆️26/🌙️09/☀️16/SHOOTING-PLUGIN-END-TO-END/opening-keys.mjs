/** 🔬️ Presses the palette and the import shortcuts while the published drawing is still opening, and says what each did. Usage: bun opening-keys.mjs <origin> */
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const [origin] = process.argv.slice(2);
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), ...process.env.SEMIO_PROBE_GPU ? { args: ["--use-angle=metal", "--ignore-gpu-blocklist"] } : {}, channel: "chromium" });
const mod = process.platform === "darwin" ? "Meta" : "Control";
const open = async () => {
  const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1000 } })).newPage();
  await page.goto(origin, { waitUntil: "domcontentloaded" });
  await page.locator("[data-semio-document-switch]").first().waitFor({ state: "attached", timeout: 120_000 });
  await page.waitForTimeout(Number(process.argv[3] ?? 300));
  const covered = () => page.locator("[data-semio-document-switch]").count().then(count => count > 0);
  return { page, covered };
};
{
  const { page, covered } = await open();
  console.log("palette: cover up at press", await covered());
  await page.keyboard.press(`${mod}+p`);
  const input = page.locator("[role='dialog'] [data-slot='command-input']").first();
  console.log("palette: shown", await input.waitFor({ state: "visible", timeout: 2_000 }).then(() => true, () => false), "cover up", await covered());
  await page.keyboard.type("Exp");
  console.log("palette: typed", JSON.stringify(await input.inputValue().catch(() => null)), "cover up", await covered());
  await page.keyboard.press("Escape");
  console.log("palette: closed by Escape", await input.waitFor({ state: "hidden", timeout: 2_000 }).then(() => true, () => false));
  await page.context().close();
}
{
  const { page, covered } = await open();
  const choosers = [];
  page.on("filechooser", chooser => choosers.push(performance.now() - pressed));
  console.log("import: cover up at press", await covered());
  const pressed = performance.now();
  await page.keyboard.press(`${mod}+i`);
  await page.keyboard.press(`${mod}+i`);
  await page.waitForTimeout(8_000);
  console.log("import: file choosers", choosers.length, "after ms", choosers.map(Math.round).join(", "), "cover up", await covered());
  await page.context().close();
}
await browser.close();
