/** 🌲️ Opens the second example after a wait, optionally on a slowed processor and with few frames, and tells whether the opening cover goes away. Usage: bun example-probe.mjs <origin> <wait ms> <slowdown> <frame ms> [visits] */
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const [origin, wait = "0", slowdown = "1", frame = "0", visits = "1"] = process.argv.slice(2);
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), args: ["--use-angle=metal", "--ignore-gpu-blocklist"], channel: "chromium" });
const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, colorScheme: "dark" }), page = await context.newPage();
if (Number(frame)) await page.addInitScript(ms => { window.requestAnimationFrame = run => setTimeout(() => run(performance.now()), ms); window.cancelAnimationFrame = clearTimeout; }, Number(frame));
const lines = [];
page.on("console", message => { if (true) lines.push(message.text().slice(0, 240)); });
await page.goto(origin, { waitUntil: "domcontentloaded" });
await page.locator(".semio-icon-render-host img").first().waitFor({ timeout: 60_000 });
await page.waitForTimeout(Number(wait));
for (let visit = 1; visit < Number(visits); visit++) {
  await page.reload({ waitUntil: "domcontentloaded" });
  await page.locator(".semio-icon-render-host img").first().waitFor({ timeout: 60_000 });
  await page.waitForTimeout(Number(wait));
}
if (Number(slowdown) > 1) await (await context.newCDPSession(page)).send("Emulation.setCPUThrottlingRate", { rate: Number(slowdown) });
await page.getByRole("combobox", { name: "Example", exact: true }).click();
await page.getByRole("option").nth(1).click();
const started = Date.now(), cover = page.getByText("Reading your document", { exact: true });
const covered = await cover.waitFor({ state: "attached", timeout: 5_000 }).then(() => true, () => false);
const gone = await cover.waitFor({ state: "detached", timeout: 30_000 }).then(() => true, () => false);
console.log(covered ? "cover seen" : "no cover", `wait ${wait} slowdown ${slowdown} frame ${frame} visits ${visits}:`, gone ? `open after ${Date.now() - started} ms` : "HANGS", lines.slice(-30));
const saved = await page.getByText("Saved in this browser").first().waitFor({ timeout: 40_000 }).then(() => `saved after ${Date.now() - started} ms`, () => "never saved"); console.log(saved, "example", await page.getByRole("combobox", { name: "Example", exact: true }).innerText(), "covers", await page.locator("[data-semio-document-opening],[data-semio-document-switch]").count(), lines.filter(line => !line.startsWith("[TRACE]")).slice(-6));
console.log("  drawing of the forest:", await page.locator(".semio-icon-render-host img").count(), "status:", await page.getByText(/Saving…|Saved in this browser/).first().innerText().catch(() => "?"));
await browser.close();
