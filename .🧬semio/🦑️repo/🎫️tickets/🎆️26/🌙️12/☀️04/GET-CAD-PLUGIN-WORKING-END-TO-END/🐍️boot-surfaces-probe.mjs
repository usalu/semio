import { chromium } from "playwright";
import { writeFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";

/** 🔭 Boots the cad page headless, lists every surface (mesh/instance counts, canvas size) and dumps console, then screenshots. */
const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6020/?plugin=cad";
const out = join(import.meta.dir, "🗑️generated", "boot");
mkdirSync(out, { recursive: true });
const lines = [];
const browser = await chromium.launch({ headless: true, args: ["--use-angle=metal"] });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const t0 = Date.now();
page.on("console", (m) => lines.push(`${Date.now() - t0} ${m.type()} ${m.text().slice(0, 800)}`));
page.on("pageerror", (e) => lines.push(`${Date.now() - t0} pageerror ${String(e).slice(0, 800)}`));
await page.goto(url, { waitUntil: "domcontentloaded" });
await page.waitForTimeout(Number(process.env.SEMIO_PROBE_SECONDS ?? 60) * 1000);
const surfaces = await page.evaluate(() => [...document.querySelectorAll("[data-surface-id]")].map((el) => {
  const p = (n) => { try { return JSON.parse(el.getAttribute(n) ?? "null"); } catch { return null; } };
  const r = el.getBoundingClientRect();
  return { id: el.getAttribute("data-surface-id"), w: Math.round(r.width), h: Math.round(r.height), meshes: (p("data-meshes-json") ?? []).length, instances: (p("data-instances-json") ?? []).length, images: el.querySelectorAll("img,canvas").length };
}));
await page.screenshot({ path: join(out, "boot.png") });
writeFileSync(join(out, "console.txt"), lines.join("\n"));
const faults = lines.filter((l) => /pageerror|\berror\b/i.test(l));
console.log(JSON.stringify({ surfaces, faults: faults.length, sample: faults.slice(0, 6) }, null, 1));
await browser.close();
