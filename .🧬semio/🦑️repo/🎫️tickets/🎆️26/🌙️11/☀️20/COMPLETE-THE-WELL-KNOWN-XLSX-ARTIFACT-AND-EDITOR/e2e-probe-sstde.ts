import {join} from "node:path";
import {root, session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
const {detailsControlId} = await import(join(root, "✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🎯️details/🟦️.ts"));
const locale = (process.argv[2] ?? "de") as "en" | "de";
const out = join(import.meta.dir, "🗑️generated/e2e/probe-sstde");
const s = await session(locale, process.env.SERVE ?? "http://127.0.0.1:6072/", out);
const w = workbook(s), {page} = s;
const dump = () => page.evaluate(() => [...document.querySelectorAll('[role="treeitem"][id*="snapshot-details"]')].map(e => `${e.id.split("/").pop()!.slice(-24)}|${e.getAttribute("aria-expanded")}|${((e as HTMLElement).innerText ?? "").trim().split("\n")[0]!.slice(0, 30)}`).filter(t => !/(Item|Eintrag) [0-9]\|/.test(t) || /true/.test(t)));
try {
  page.on("console", m => { const t = m.text(); if (/tree-window|fixed-capacity|DEBUG\] (row|cost|try)/i.test(t)) console.log("console", t.slice(0, 200)); });
  await s.boot();
  await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  await s.waitFor(60_000, async () => (await w.value("Calc", "A1")) !== null);
  const sst = await w.partIndex("xl/sharedStrings.xml"), wb = await w.partIndex("xl/workbook.xml");
  console.log("parts", sst, wb);
  for (const ptr of [`/xmlParts/${sst}/document/root/children/0/children/0/children/0/text`, `/xmlParts/${wb}/document/root/children/0/children/1/attrs/0/value`]) {
    await w.openChain(ptr);
    const present = await page.locator(`[data-ui-node-key="${detailsControlId(ptr, "text")}"]`).count();
    console.log(ptr, "present", present);
    if (!present) console.log((await dump()).join("\n"));
  }
  await s.shot("sstde");
} finally { await s.browser.close(); }
