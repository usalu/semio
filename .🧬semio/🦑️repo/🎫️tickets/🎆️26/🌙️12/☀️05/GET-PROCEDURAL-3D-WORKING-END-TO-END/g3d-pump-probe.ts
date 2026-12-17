/** 🔬️ Serves the SOURCE flow host (instrumented) in place of the stale served copy and reports pump rounds, held requests and busy time at rest; usage: bun g3d-pump-probe.ts [seconds] [source|served]. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
import { readFileSync } from "node:fs";
const [seconds = "40", mode = "source"] = process.argv.slice(2);
const root = "/Users/ueli/Documents/semio/";
const sourcePath = process.env.PUMP_HOST ?? root + "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🖥️host/🏃️runtime/🟨️.js";
const servedPath = root + ".cache/b/p/m/browser/prototype/flow/🖥️host/🟨️.js";
const instrument = (text: string) => text
  .replace("const pollTurn = (pointer, capacity) => {", "const pollTurn = (pointer, capacity) => { globalThis.__polls = (globalThis.__polls ?? 0) + 1;")
  .replace("return { state, start, cancel,", "return (globalThis.__flowHost = { state, start, cancel,")
  .replace(/terminalIsEmpty: \(\) => exports\.flow_bridge_terminal_is_empty\(\) === 1 \};\n\}/, "terminalIsEmpty: () => exports.flow_bridge_terminal_is_empty() === 1 });\n}");
const body = instrument(readFileSync(mode === "served" ? servedPath : sourcePath, "utf8"));
const browser = await chromium.launch({ args: ["--js-flags=--max-old-space-size=1024"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
let routed = 0;
await page.route(/flow\/.*host.*\.js(\?.*)?$/, async (route) => { routed += 1; await route.fulfill({ status: 200, contentType: "text/javascript", body }); });
page.on("pageerror", (e) => console.log("[pageerror]", e.message.slice(0, 300)));
page.on("console", (m) => { const t = m.text(); if (/undeclared refusal/.test(t)) console.log("[page " + m.type() + "]", t.slice(0, 300)); });
await page.goto("http://127.0.0.1:6018/");
await page.waitForSelector("[id='framework.panel.artifact']", { timeout: 60000 });
await page.waitForTimeout(8000);
const skip = page.locator("[id='ui.introduction.skip']"); if (await skip.count()) await skip.click().catch(() => {});
await page.locator("[id='framework.panel.artifact']").click();
for (let i = 0; i < Number(seconds) / 5; i++) {
  const a = await page.evaluate(() => globalThis.__polls ?? 0);
  await page.waitForTimeout(5000);
  const r = await page.evaluate((a0) => { const h = (globalThis as any).__flowHost; return { polls: ((globalThis as any).__polls ?? 0) - a0, prog: (globalThis as any).__prog ?? 0, msgs: (globalThis as any).__msgs ?? 0, host: !!h, held: h?.heldRequests?.().length, idle: h?.state?.idleRounds, pumping: h?.state?.pumping }; }, a);
  console.log(`t+${(i + 1) * 5}s`, JSON.stringify(r));
}
console.log("routed", routed);
await browser.close();
