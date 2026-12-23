/** 🔬️ Does an edited document come back after a page reload? URL, stored event files, the whole console after the reload, what the page shows, and what the
 * File menu, the Artifact panel and History offer. Usage: `bun probe-reload.ts` */
import { appendFileSync, mkdirSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

const out = join(import.meta.dir, "../🗑️generated/pane/reload");
mkdirSync(out, { recursive: true });
const log = join(out, "console.log");
writeFileSync(log, "");
const data = join(import.meta.dir, "../🗑️generated/d");

await inBrowser(async (j) => {
  const started = Date.now();
  let after = false;
  j.page.on("console", (message) => { const text = message.text(); if (!text.startsWith("[stallprobe]")) appendFileSync(log, `${after ? "after " : ""}${((Date.now() - started) / 1000).toFixed(1)}s ${message.type()} ${text.slice(0, 2000)}\n`); });
  const stored = () => readdirSync(data, { recursive: true, encoding: "utf8" }).filter((name) => name.endsWith("events.semio")).map((name) => ({ name, held: statSync(join(data, name)) })).filter(({ held }) => held.mtimeMs > started).map(({ name, held }) => `${name.slice(0, 40)}…${name.slice(-50)}=${held.size}`);
  const state = async (label: string) => {
    console.log(`[probe] ${label}: url ${j.page.url()}; sheets grid Data ${await j.grid("Data").isVisible()}; stored ${JSON.stringify(stored())}`);
    console.log(`[probe] ${label}: storage ${await j.page.evaluate(async () => JSON.stringify({ local: Object.keys(localStorage), session: Object.keys(sessionStorage), databases: (await indexedDB.databases()).map((database) => database.name) }).slice(0, 900))}`);
    console.log(`[probe] ${label}: notices ${JSON.stringify((await j.s.notices()).slice(-3))}; dialogs ${await j.page.getByRole("dialog").count()}`);
    await j.shot(label.replaceAll(" ", "-"));
  };
  await j.open(workbook([{ name: "Data", cells: rowCells([[1, 2], [3, 4]]) }]), "Reload.xlsx", "Data", { A1: "1" });
  await j.type("Data", "B2", "77");
  await j.page.waitForTimeout(5_000);
  await state("before reload");
  after = true;
  await j.page.reload();
  await j.page.waitForTimeout(25_000);
  await state("25 s after reload");
  for (const menu of ["File", "Window"]) {
    await j.page.getByRole("menuitem", { name: menu }).first().click({ timeout: 10_000 }).catch(() => j.page.getByText(menu, { exact: true }).first().click({ timeout: 5_000 }).catch(() => undefined));
    await j.page.waitForTimeout(1_000);
    console.log(`[probe] menu ${menu}: ${JSON.stringify(await j.page.getByRole("menuitem").allTextContents())}`);
    await j.page.keyboard.press("Escape");
  }
  for (const panel of ["Artifact", "History"]) {
    await j.page.getByText(panel, { exact: true }).first().click({ timeout: 10_000 }).catch(() => console.log(`[probe] no ${panel} tab`));
    await j.page.waitForTimeout(2_000);
    await j.shot(`panel-${panel}`);
    console.log(`[probe] panel ${panel}: ${(await j.page.locator("body").innerText()).replaceAll("\n", " | ").slice(0, 500)}`);
  }
})("en", "reload", out).catch((error) => console.log(`[probe] stopped: ${String(error).slice(0, 300)}`));
