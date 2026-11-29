import {session} from "./e2e-harness.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
import {join} from "node:path";
const s = await session("en", "http://127.0.0.1:6073/", join(import.meta.dir, "🗑️generated/open/diag"));
try {
  await s.boot();
  await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  await s.page.waitForTimeout(3000);
  await s.clickAction("insertSnapshotValue", true);
  await s.page.waitForTimeout(1500);
  console.log("FORM", JSON.stringify(await s.page.evaluate(() => [...document.querySelectorAll('[id*="insertSnapshotValue"]')].map(e => e.tagName + "#" + e.id))));
  await s.shot("insert-form");
} catch (e) { console.log("ERR", String(e).slice(0, 400)); } finally { await s.browser.close().catch(() => undefined); }
