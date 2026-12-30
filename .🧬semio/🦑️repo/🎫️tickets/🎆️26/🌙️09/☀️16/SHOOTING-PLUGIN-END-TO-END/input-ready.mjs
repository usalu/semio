/** ⏱️ Measures when the published editor answers its first keys and commands after a cold start, and prints its warnings. Usage: bun input-ready.mjs <origin> [seconds] */
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const [origin, seconds = "60"] = process.argv.slice(2);
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), ...process.env.SEMIO_PROBE_GPU ? { args: ["--use-angle=metal", "--ignore-gpu-blocklist"] } : {}, channel: "chromium" });
const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1000 }, acceptDownloads: true })).newPage();
const started = performance.now(), at = () => `${((performance.now() - started) / 1000).toFixed(1)} s`;
const said = message => console.log(at(), message);
page.on("console", message => { if (["warning", "error"].includes(message.type())) said(`${message.type()}: ${message.text().slice(0, 260)}`); });
page.on("download", item => said(`download ${item.suggestedFilename()}`));
await page.goto(origin, { waitUntil: "domcontentloaded" });
await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") !== null || document.querySelector("[data-semio-os-ready]"), null, { timeout: 120_000 });
said("ready mark");
await page.locator(".semio-icon-render-host img").first().waitFor({ timeout: 120_000 });
said("drawing shown");
const input = page.locator("[role='dialog'] [data-slot='command-input']").first(), mod = process.platform === "darwin" ? "Meta" : "Control";
let opened = 0;
while (performance.now() - started < Number(seconds) * 1000) {
  await page.keyboard.press(`${mod}+p`);
  const shown = await input.waitFor({ state: "visible", timeout: 1_000 }).then(() => true, () => false);
  if (!shown) { said("palette did not open"); continue; }
  said("palette open");
  await page.waitForTimeout(1_500);
  if (!await input.isVisible()) { said("palette closed by itself"); continue; }
  await input.fill("Export Document as JSON", { timeout: 5_000 }).catch(error => said(error.message.split("\n")[0]));
  const row = page.getByText("Export Document as JSON", { exact: true }).last();
  if (!await row.click({ timeout: 5_000 }).then(() => true, () => false)) { said(`no command row; palette shows: ${(await page.locator("[role='dialog']").innerText().catch(() => "")).slice(0, 200).replace(/\n/g, " | ")}`); await page.keyboard.press("Escape"); continue; }
  said("export chosen");
  await page.waitForTimeout(6_000);
  if (++opened === 3) break;
}
await browser.close();
