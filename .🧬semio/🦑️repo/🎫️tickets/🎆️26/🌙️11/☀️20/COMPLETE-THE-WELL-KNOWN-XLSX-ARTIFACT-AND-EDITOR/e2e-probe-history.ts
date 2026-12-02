import {writeFileSync} from "node:fs";
import {join} from "node:path";
import {matrix, session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
const locale = (process.argv[2] ?? "en") as "en" | "de";
const out = join(import.meta.dir, "🗑️generated/probe-history", locale);
const s = await session(locale, process.argv[3] ?? "http://127.0.0.1:6073/", out);
const {page} = s, {setCell} = workbook(s);
const dump = async (tag: string) => {
  const rows = await page.evaluate(() => [...document.querySelectorAll('[id*="framework.history"]')].filter(e => !/actions|undo|redo|checkpoint|checkin|createAlt|filter|Checkpoint/i.test(e.id)).map(e => `${e.tagName}#${e.id.replace(/^.*framework\.panel\.history\//, "")} role=${e.getAttribute("role")} exp=${e.getAttribute("aria-expanded")} txt=${((e as HTMLElement).innerText ?? "").replace(/\s+/g, " ").slice(0, 80)} btns=${[...e.querySelectorAll("button")].map(b => b.getAttribute("aria-label") + ":" + b.id.slice(-30)).join(",")}`));
  writeFileSync(join(out, `${tag}.txt`), rows.join("\n")); console.log(tag, rows.length); console.log(rows.join("\n").slice(0, 3000));
};
try {
  await s.boot();
  await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  await page.setViewportSize({width: 1600, height: 1700}); await matrix.raiseHistory(page); await page.waitForTimeout(2500);
  await setCell("Calc", "A1", "10"); await page.waitForTimeout(1500);
  await dump("a-before-expand");
  const row = page.locator('[id$="framework.history.entry.1"], [id$="framework.history.entry.3"]').first();
  console.log("row id", await row.getAttribute("id"));
  await page.locator('[id$="/framework.history.actions"]').first().click(); await page.waitForTimeout(1500);
  await row.click(); await page.waitForTimeout(6000);
  await dump("b-after-click");
  const win = await page.evaluate(() => [...document.querySelectorAll("[data-tree-window-total], [data-tree-window-key], [data-window-total]")].map(e => `${e.tagName}#${e.id.slice(-60)} ${[...e.attributes].filter(a => /window|total/.test(a.name)).map(a => a.name + "=" + a.value).join(" ")}`));
  console.log("windows", JSON.stringify(win));
  const sub = await page.evaluate(() => { const r = document.querySelector('[id$="framework.history.entry.1"]'); const next = r?.nextElementSibling; return {next: next ? `${next.tagName}#${next.id} ${(next as HTMLElement).innerText?.slice(0, 80)}` : null, parent: r?.parentElement?.id.slice(-60), kids: r ? [...r.parentElement!.children].map(c => c.id.slice(-50) + "|" + ((c as HTMLElement).innerText ?? "").slice(0, 30)) : []}; });
  console.log("sub", JSON.stringify(sub));
  await row.evaluate(el => el.scrollIntoView({block: "start"})); await page.waitForTimeout(3000);
  console.log("after-scrollIntoView", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("[data-tree-window-key]")].filter(e => /entry/.test(e.getAttribute("data-tree-window-key") ?? "")).map(e => e.getAttribute("data-tree-window-key") + ":" + e.getAttribute("data-tree-window-length") + "/" + e.getAttribute("data-tree-window-total"))), "mut", await page.locator('[id*="framework.history.mutation."]').count()));
  const box = await row.boundingBox(); console.log("rowbox", JSON.stringify(box));
  if (box) { await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2); await page.mouse.wheel(0, 120); await page.waitForTimeout(1500); await page.mouse.wheel(0, -120); await page.waitForTimeout(1500); }
  console.log("after-scroll", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("[data-tree-window-key]")].map(e => e.getAttribute("data-tree-window-key") + ":" + e.getAttribute("data-tree-window-length") + "/" + e.getAttribute("data-tree-window-total")))));
  console.log("children", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll('[id*="framework.history"]')].map(e => e.id.slice(-70)))));
  await row.click(); await page.waitForTimeout(800); await row.click(); await page.waitForTimeout(4000);
  console.log("after-recycle", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("[data-tree-window-key]")].map(e => e.getAttribute("data-tree-window-key") + ":" + e.getAttribute("data-tree-window-length") + "/" + e.getAttribute("data-tree-window-total")))));
  await row.hover(); await page.waitForTimeout(500);
  await dump("c-after-hover");
  await s.shot("probe");
} catch (e) { console.log("ERR", String(e).slice(0, 400)); await s.shot("err"); }
await s.browser.close().catch(() => undefined);
