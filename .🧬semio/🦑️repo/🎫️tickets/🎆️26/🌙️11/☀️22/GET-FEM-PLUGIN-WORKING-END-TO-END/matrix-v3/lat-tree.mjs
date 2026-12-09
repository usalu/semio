import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
const out = fileURLToPath(new URL("../🗑️generated/lat/", import.meta.url));
const app = { ...APPS["3d"] };
const browser = await chromium.launch();
const x = new Ctx(app, browser, { out, shots: out });
await x.init();
try {
  console.log("boot", await x.boot(150000));
  await x.page.waitForTimeout(1500);
  const samples = await x.page.evaluate(async () => {
    const res = [];
    for (let i = 0; i < 14; i++) {
      const bodies = [...document.querySelectorAll("[data-tree-window-key]")];
      const roots = new Set();
      const rows = bodies.map(e => {
        const r = e.getBoundingClientRect(); let sc = e.parentElement; const cands = [];
        for (; sc; sc = sc.parentElement) { const cs = getComputedStyle(sc); if (sc.getAttribute("data-slot") === "scroll-area" || /auto|scroll/.test(cs.overflowY)) { cands.push([sc.getAttribute("data-slot") ?? sc.tagName, sc.clientHeight, sc.scrollHeight, Math.round(sc.getBoundingClientRect().top)]); } }
        return { key: e.getAttribute("data-tree-window-path") || e.getAttribute("data-tree-window-key"), total: e.getAttribute("data-tree-window-total"), off: e.getAttribute("data-tree-window-offset"), len: e.getAttribute("data-tree-window-length"), ext: e.getAttribute("data-tree-window-row-extent"), top: Math.round(r.top), h: Math.round(r.height), rowsInDom: e.querySelectorAll("[data-tree-window-row]").length, panel: e.closest("[id^='framework.panelTab']")?.id ?? "", sc: cands.slice(0, 3) };
      });
      res.push(rows); await new Promise(r => setTimeout(r, 55));
    }
    return res;
  });
  writeFileSync(`${out}tree-samples.json`, JSON.stringify(samples, null, 1));
  console.log("samples", samples.length, "containers", samples[0].length);
  for (const s of samples.slice(0, 6)) console.log(s.map(c => `${c.key}[${c.total}/${c.off}+${c.len} top=${c.top} h=${c.h} dom=${c.rowsInDom}]`).join(" "));
} catch (e) { console.log("ERR", e.stack.slice(0, 300)); } finally { await browser.close(); }
