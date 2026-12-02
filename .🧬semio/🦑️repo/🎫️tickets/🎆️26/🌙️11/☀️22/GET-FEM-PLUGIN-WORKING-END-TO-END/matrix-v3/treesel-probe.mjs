import { chromium } from "playwright";
import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const OUT = fileURLToPath(new URL("../🗑️generated/treesel/", import.meta.url));
const app = APPS["2d"], mode = process.argv[2] ?? "two";
const browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { out: "treesel", shots: "treesel" }); await x.init(); await x.boot(300000);
const T = Date.now(), log = (...a) => console.log(((Date.now() - T) / 1000).toFixed(1), ...a);
const rows = async () => { await x.workbench(); return x.artTree().evaluate(t => [...t.querySelectorAll("[role=treeitem],[role=button],[role=group],button")].slice(0, 80).map(e => `${e.getAttribute("role") ?? e.tagName}|${(e.innerText ?? "").replace(/\s+/g, " ").slice(0, 50)}|exp=${e.getAttribute("aria-expanded")}|sel=${e.getAttribute("aria-selected")}`)); };
log("rows0", JSON.stringify((await rows()).slice(0, 40)));
if (mode !== "none") {
  const edits = mode === "two" ? [["Start", "element.start", "n1"], ["End", "element.end", "n2"]] : [["End", "element.end", "n2"]];
  for (const [f, k, v] of edits) log("edit", f, JSON.stringify(await x.editField(app.rows.element, f, { keys: [k], value: v, group: "Elements" })).slice(0, 200));
}
log("expand", await x.expandGroup("Materials"));
const row = await x.findRow(app.rows.material); log("row", !!row, row && (await row.innerText()).slice(0, 60));
const before = await x.selection(); log("sel before", JSON.stringify(before).slice(0, 120));
await row.click({ timeout: 8000 });
for (let i = 0; i < 8; i++) { await x.page.waitForTimeout(5000); const s = await x.selection(); log("t+", (i + 1) * 5, JSON.stringify(s).slice(0, 120)); if (s.id !== before.id && !s.summary) break; }
const keep = x.logs.filter(l => !/vite|HMR|DevTools/i.test(l.text)); log("console", keep.length);
writeFileSync(OUT + `console-${mode}.txt`, keep.map(l => `${((l.t - x.t0) / 1000).toFixed(1)} ${l.type} ${l.text}`).join("\n"));
await browser.close();
