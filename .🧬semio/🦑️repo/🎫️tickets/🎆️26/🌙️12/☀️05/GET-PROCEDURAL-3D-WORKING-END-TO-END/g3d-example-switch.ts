/** 🔀️ Selects one example through the fixture combobox like the journeys do, opens the artifact panel and logs node states every 500 ms; usage: bun g3d-example-switch.ts [example-id] [seconds] [lang]. */
import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const example = process.argv[2] ?? "mesh-workbench", seconds = Number(process.argv[3] ?? "20"), lang = process.argv[4] ?? "en";
const browser = await launchBrowserV1();
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: lang });
if (process.env.G3D_DIAG === "1") await context.addInitScript(() => globalThis.localStorage?.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
const page = await context.newPage();
const diag: string[] = [];
if (process.env.G3D_DIAG === "1") page.on("worker", (w: any) => { const tag = `w${(globalThis as any).__wi = ((globalThis as any).__wi ?? 0) + 1}`; w.on("console", (m: any) => diag.push(`{${tag}} ${Date.now()} ${m.text()}`)); });
await page.goto(process.env.SEMIO_TEST_SERVICE_ORIGIN ?? "http://127.0.0.1:6018/");
await page.waitForSelector("[id='framework.panel.artifact']", { timeout: 60000 });
await page.waitForTimeout(5000);
const skip = page.locator("[id='ui.introduction.skip']"); if (await skip.count()) await skip.click().catch(() => {});
const states = async () => (await page.locator("[role='treeitem']").allInnerTexts().catch(() => [])).map(s => s.replace(/\s+/g, " ").trim()).filter(s => /Evaluated|Queued|Computing|Blocked|Error|Ausgewertet|Warteschlange|Berechnung|Blockiert|Fehler/.test(s));
console.log("before", JSON.stringify(await states()));
await page.locator("[id='playground.navbar.fixture']").click();
const options = await page.locator("[role='option']").allInnerTexts();
console.log("options", JSON.stringify(options));
const t0 = Date.now();
await page.locator("[role='option']").filter({ hasText: new RegExp(example === "mesh-workbench" ? "Mesh Workbench|Netzwerkstatt" : example, "i") }).first().click();
await page.locator("[id='framework.panel.artifact']").click();
let last = "";
while (Date.now() - t0 < seconds * 1000) {
  const now = JSON.stringify((await states()).map(s => s.slice(0, 40)));
  if (now !== last) { console.log(`t+${((Date.now() - t0) / 1000).toFixed(1)}s ${now}`); last = now; }
  await page.waitForTimeout(250);
}
if (process.env.G3D_DIAG === "1") (await import("node:fs")).writeFileSync(new URL("./🗑️generated/example-switch-diag.log", import.meta.url), diag.join("\n"));
await browser.close();
