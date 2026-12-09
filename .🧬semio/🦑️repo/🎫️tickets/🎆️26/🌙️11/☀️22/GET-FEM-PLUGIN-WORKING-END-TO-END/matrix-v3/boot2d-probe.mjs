/** 🩺️ Boots the 2D editor, logs every console line (worker included) with timestamps and the Results caption for a while. */
import { chromium } from "playwright";
import { writeFileSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = fileURLToPath(new URL("../🗑️generated/boot2d/", import.meta.url));
mkdirSync(out + "shots", { recursive: true });
const browser = await chromium.launch();
const x = new Ctx(APPS[process.argv[2] ?? "2d"], browser, { out, shots: out + "shots" });
await x.init(); await x.page.addInitScript(() => { try { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); } catch {} });
const t0 = Date.now(); const full = []; x.page.on("console", m => full.push(`${Date.now() - t0} ${m.text()}`));
await x.page.goto(x.app.url).catch(() => {});
for (let i = 0; i < Number(process.argv[3] ?? 20); i++) {
  await sleep(3000);
  const cap = await x.page.evaluate(() => [...document.querySelectorAll("*")].filter(e => e.children.length === 0 && /Pending|Residual/.test(e.textContent)).map(e => e.textContent.trim()).slice(0, 3)).catch(e => String(e));
  console.log(((Date.now() - t0) / 1000).toFixed(0) + "s", JSON.stringify(cap), "logs", x.logs.length);
}
writeFileSync(out + "console.txt", x.logs.map(l => `${l.t - t0} ${l.type} ${l.text}`).join(String.fromCharCode(10))); writeFileSync(out + "full.txt", full.join(String.fromCharCode(10)));
await x.page.screenshot({ path: out + "shots/end.png" });
await browser.close();
