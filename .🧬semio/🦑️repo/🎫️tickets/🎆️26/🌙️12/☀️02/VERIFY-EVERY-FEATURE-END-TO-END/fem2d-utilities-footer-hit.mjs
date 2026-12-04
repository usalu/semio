import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const verify = process.argv.includes("--verify");
const app = { ...APPS["2d"], url: "http://127.0.0.1:6248/?plugin=fem2d&role=editor" };
const out = fileURLToPath(new URL("./🗑️generated/fem2d-utilities-footer-hit-" + (verify ? "geometry" : "original") + "/", import.meta.url));
await mkdir(out, { recursive: true });
const browser = await chromium.launch();
const context = new Ctx(app, browser, { out, shots: out });
const samples = [];
try {
  await context.init();
  await context.boot(180000);
  const toggle = context.modelPanel().getByRole("button", { name: /^Utilities/ }).first();
  const measure = () => toggle.evaluate(element => {
    const box = element.getBoundingClientRect();
    const footer = document.querySelector('[data-layout-band="end"]');
    const hit = document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2);
    return {
      centerHit: element.contains(hit),
      hitLabel: hit?.textContent?.trim().slice(0, 60),
      bottom: box.bottom,
      footerTop: footer?.getBoundingClientRect().top,
      expanded: element.getAttribute("aria-expanded"),
      placement: Array.from((function* () { for (let node = element; node; node = node.parentElement) yield node; })()).slice(0, 20).map(node => {
        const rect = node.getBoundingClientRect();
        const style = getComputedStyle(node);
        return { slot: node.getAttribute("data-slot"), id: node.id, top: rect.top, bottom: rect.bottom, inlineReserve: node.getAttribute("data-safe-area-inline"), blockReserve: node.getAttribute("data-safe-area-block"), position: style.position, cssBottom: style.bottom, clearanceBottom: style.getPropertyValue("--layout-clearance-bottom"), shell: node.classList.contains("semio-scope") };
      }),
      layoutResources: performance.getEntriesByType("resource").map(entry => entry.name).filter(name => decodeURIComponent(name).includes("/📐️Layout/")),
    };
  });
  const result = await measure();
  samples.push(result);
  if (verify) {
    assert.equal(result.centerHit, true, "the dock footer must leave the Model Utilities button reachable");
    assert.ok(result.bottom <= result.footerTop + 1, JSON.stringify(result));
    await toggle.click();
    await context.modelPanel().getByRole("button", { name: "Direct Select", exact: true }).waitFor({ state: "visible", timeout: 10000 });
    samples.push(await measure());
  }
  console.log(JSON.stringify(samples));
} finally {
  await writeFile(out + "/evidence.json", JSON.stringify(samples, null, 2));
  await browser.close();
}

