import {join} from "node:path";
import {root, session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {budgetWorkbook} from "./e2e-fixture.ts";
const {detailsControlId} = await import(join(root, "✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🎯️details/🟦️.ts"));
const out = join(import.meta.dir, "🗑️generated/e2e/probe-xmlclick");
const s = await session("en", process.env.SERVE ?? "http://127.0.0.1:6072/", out);
const w = workbook(s), {page} = s;
const dump = (label: string) => page.evaluate((label) => ({label, items: [...document.querySelectorAll('[role="treeitem"][id*="snapshot-details"]')].map(e => `${e.id.split("/").pop()!.slice(-24)}|${e.getAttribute("aria-expanded")}|${((e as HTMLElement).innerText ?? "").trim().split("\n")[0]!.slice(0, 30)}`).filter(t => !/Item [0-9]\|/.test(t) || /true/.test(t))}), label);
try {
  page.on("console", m => { const t = m.text(); if (/tree-window|fixed-capacity|fault|refus|snapshot-details|\[DEBUG\] xml/i.test(t) && !/retained store|archive\/replacement/.test(t)) console.log("console", t.slice(0, 300)); });
  await s.boot();
  await s.openViaPicker(budgetWorkbook(), "Budget.xlsx");
  await s.waitFor(60_000, async () => (await w.value("Data", "A1")) !== null);
  const ws = await w.partIndex("xl/worksheets/sheet1.xml");
  for (const p of [`/xmlParts`, `/xmlParts/${ws}`, `/xmlParts/${ws}/document`]) { await w.openChain(p + "/x"); }
  console.log(JSON.stringify(await dump("before")));
  const key = detailsControlId(`/xmlParts/${ws}/document/root`, "text").replace(/-text$/, "");
  const item = page.locator(`[role="treeitem"][id*="snapshot-details"][id$="${key}"]`).first();
  console.log("count", await item.count(), "attr", await item.getAttribute("aria-expanded"));
  await item.dispatchEvent("click");
  for (const ms of [500, 2000, 5000]) { await page.waitForTimeout(ms); console.log(ms, "attr", await item.getAttribute("aria-expanded"), "count", await item.count()); }
  console.log(JSON.stringify(await dump("after")));
  const sd = page.locator(`[role="treeitem"][id*="snapshot-details"][id$="${detailsControlId(`/xmlParts/${ws}/document/root/children/2`, "text").replace(/-text$/, "")}"]`).first();
  console.log("sheetData count", await sd.count(), await sd.getAttribute("aria-expanded"));
  await sd.dispatchEvent("click");
  for (const ms of [800, 3000]) { await page.waitForTimeout(ms); console.log(ms, "sheetData attr", await sd.getAttribute("aria-expanded")); console.log(JSON.stringify(await dump("after-sd"))); }
  await s.shot("click");
} finally { await s.browser.close(); }
