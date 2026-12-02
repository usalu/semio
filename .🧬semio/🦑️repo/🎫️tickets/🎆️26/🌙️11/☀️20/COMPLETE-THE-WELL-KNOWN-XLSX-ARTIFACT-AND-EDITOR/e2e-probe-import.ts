import {readFileSync} from "node:fs";
import {join} from "node:path";
import {matrix, session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
const out = join(import.meta.dir, "🗑️generated/probe-import");
const s = await session("en", process.argv[2] ?? "http://127.0.0.1:6073/", out);
const lines: string[] = [];
s.page.on("console", m => { const t = m.text(); if (!/TRACE|DevTools|\[stale\]|step \d+00 stage|vite\]/.test(t)) lines.push(`${m.type()}: ${t.slice(0, 500)}`); });
s.page.on("pageerror", e => lines.push("pageerror: " + e.message.slice(0, 500)));
const {value, setCell} = workbook(s);
try {
  await s.boot();
  await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  await s.waitFor(90_000, async () => (await value("Calc", "A1")) !== null);
  await setCell("Calc", "A1", "11");
  const stage = process.env.PROBE_STAGE ?? "";
  if (stage.includes("alt") || stage.includes("cp") || stage.includes("hist")) {
    await matrix.raiseHistory(s.page); await s.page.waitForTimeout(1500);
    if (stage.includes("cp")) { await s.page.locator('[id$="/framework.history.commitCheckpoint"]').first().click(); await s.page.waitForTimeout(1500); await setCell("Calc", "A1", "12"); }
    if (stage.includes("alt")) { await s.page.locator('[id$="/framework.history.createAlternative"]').first().click(); await s.page.waitForTimeout(2500); await setCell("Calc", "A2", "999"); }
  }
  const ex = await s.download(() => s.clickAction("exportArtifactDocument"), join(out, "doc.semio-archive"));
  console.log("export", ex.ok);
  const bytes = new Uint8Array(readFileSync(ex.ok ? ex.path : ""));
  const before = await s.windowIds(), seen = (await s.notices()).length;
  s.page.removeAllListeners("filechooser");
  s.page.on("filechooser", c => { void c.setFiles([{name: "doc.semio-archive", mimeType: "application/octet-stream", buffer: Buffer.from(bytes)}]); });
  lines.length = 0;
  await s.clickAction("importArtifactDocument");
  for (let t = 0; t < 12; t += 1) { await s.page.waitForTimeout(15_000); console.log(`t=${(t + 1) * 15}s grids=${await s.page.locator('[role="grid"]').count()} text=${JSON.stringify(await s.page.evaluate(() => (document.body.innerText.match(/(?:Loading document|Replaying|Opening)[^\n]*/g) ?? []).slice(0, 3)))} notices=${JSON.stringify((await s.notices()).slice(seen).slice(-2))}`); if ((await s.page.locator('[role="grid"]').count()) > 0) break; }
  if ((await s.page.locator('[role="grid"]').count()) === 0) {
    await s.page.evaluate(() => (document.querySelector('[data-slot="panel-tab-button"][id="framework.panel.history"], [id="framework.panel.history"]') as HTMLElement | null)?.click());
    await s.page.waitForTimeout(30_000);
    console.log("after closing the History panel: grids", await s.page.locator('[role="grid"]').count());
  }
  const now = await s.windowIds();
  console.log("windows before", JSON.stringify(before), "now", JSON.stringify(now), "notices", JSON.stringify((await s.notices()).slice(seen)));
  console.log("grids", await s.page.locator('[role="grid"]').count(), "skeleton text", JSON.stringify(await s.page.evaluate(() => [...document.querySelectorAll('[data-window-id]')].map(e => e.getAttribute("data-window-id") + ":" + ((e as HTMLElement).innerText ?? "").slice(0, 40).replace(/\n/g, " ")))));
  await s.shot("after-import");
} catch (e) { console.log("ERR", String(e).slice(0, 300)); }
console.log(lines.slice(-30).join("\n"));
await s.browser.close().catch(() => undefined);
