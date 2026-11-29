import {session} from "./e2e-harness.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
import {join} from "node:path";
const s = await session("en", process.argv[2] ?? "http://127.0.0.1:6073/", join(import.meta.dir, "🗑️generated/open/diag"));
s.page.on("console", m => { const t = m.text(); if (!t.startsWith("semio dev") && !/typed-operation slots|vite/.test(t)) console.log("C", m.type(), t.slice(0, 600)); });
s.page.on("pageerror", e => console.log("PAGEERROR", String(e).slice(0, 500)));
s.page.on("filechooser", () => console.log("FILECHOOSER fired"));
s.page.on("requestfailed", r => console.log("REQFAIL", r.url().slice(0, 200), r.failure()?.errorText));
s.page.on("response", r => { if (r.status() >= 400) console.log("HTTP", r.status(), r.url().slice(0, 200)); });
try {
  await s.boot();
  const b = await s.spawnFromPalette("xlsx", "spawn.stdio-office.s.stdio.xlsx@ecma-376/transitional#editor");
  console.log("SPAWNED", JSON.stringify(b));
  console.log("RAIL", await s.railHas("openArtifactFile"));
  await s.shot("after-spawn");
  const before = await s.windowIds();
  await s.clickAction("openArtifactFile");
  console.log("CLICKED");
  await s.page.waitForTimeout(8000);
  await s.shot("after-click");
  console.log("WINDOWS", JSON.stringify(await s.windowIds()), "NOTICES", JSON.stringify(await s.notices()));
  console.log("TEXT", (await s.page.evaluate(() => document.body.innerText)).slice(0, 1500));
} catch (e) { console.log("ERR", String(e).slice(0, 400)); } finally { await s.browser.close().catch(() => undefined); }
