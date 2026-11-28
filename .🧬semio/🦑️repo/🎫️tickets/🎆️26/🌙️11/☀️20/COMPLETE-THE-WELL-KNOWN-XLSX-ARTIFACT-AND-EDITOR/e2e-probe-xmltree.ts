import {join} from "node:path";
import {root, session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {budgetWorkbook} from "./e2e-fixture.ts";

const {detailsControlId} = await import(join(root, "✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🎯️details/🟦️.ts"));
const out = join(import.meta.dir, "🗑️generated/e2e/probe-xmltree");
const s = await session("en", process.env.SERVE ?? "http://127.0.0.1:6072/", out);
const w = workbook(s), {page} = s;
const items = () => page.evaluate(() => [...document.querySelectorAll('[role="treeitem"][id*="snapshot-details"]')].map(e => `${e.id.split("/").pop()!.slice(-60)}|${e.getAttribute("aria-expanded")}|${((e as HTMLElement).innerText ?? "").trim().split("\n")[0]!.slice(0, 50)}`));
try {
  await s.boot();
  await s.openViaPicker(budgetWorkbook(), "Budget.xlsx");
  await s.waitFor(60_000, async () => (await w.value("Data", "A1")) !== null);
  const ws = await w.partIndex("xl/worksheets/sheet1.xml");
  console.log("sheet1 part", ws);
  const ptr = `/xmlParts/${ws}/document/root/children/2/children/1/children/1/attrs/1/value`;
  await w.openChain(ptr);
  console.log("want", detailsControlId(ptr, "text"), "\n" + (await items()).filter(t => !/Item [0-9]\|/.test(t) || /true/.test(t)).join("\n"));
  for (const p of [`/xmlParts/${ws}/document`, `/xmlParts/${ws}/document/root`, `/xmlParts/${ws}/document/root/children/2`]) console.log(p, detailsControlId(p, "text"));
  const input = page.locator(`[data-ui-node-key="${detailsControlId(ptr, "text")}"]`);
  console.log("field present", await input.count(), (await input.count()) ? await input.first().inputValue() : "");
  console.log("via", await w.editDetails(ptr, "3"));
  await s.shot("xmltree");
} finally { await s.browser.close(); }
