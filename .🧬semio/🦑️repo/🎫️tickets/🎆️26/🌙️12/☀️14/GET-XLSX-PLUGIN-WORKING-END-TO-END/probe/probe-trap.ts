/** 🔬️ The folder read-back trap after opening a large workbook: every console line with its time (the worker's guest stderr included), the size of each
 * `events.semio` as it is written, and whether the workbook is still there and takes input afterwards. Usage: `bun probe-trap.ts rows` (10 columns). */
import { appendFileSync, mkdirSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { editorId, inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

const rows = Number(process.argv[2]);
const out = join(import.meta.dir, `../🗑️generated/pane/probe-trap-${rows * 10}`);
mkdirSync(out, { recursive: true });
const log = join(out, "console.log");
writeFileSync(log, "");
const data = join(import.meta.dir, "../🗑️generated/d");
const started = Date.now();
const note = (line: string) => appendFileSync(log, `${((Date.now() - started) / 1000).toFixed(1)}s ${line}\n`);
const seen = new Map<string, number>();
const watch = setInterval(() => {
  for (const name of readdirSync(data, { recursive: true, encoding: "utf8" })) {
    if (!name.endsWith(".semio") && !name.endsWith(".db")) continue;
    const file = join(data, name);
    const held = statSync(file, { throwIfNoEntry: false });
    if (!held || held.mtimeMs < started || seen.get(file) === held.size) continue;
    seen.set(file, held.size);
    note(`file ${name.slice(-60)} ${held.size} bytes`);
  }
}, 500);
await inBrowser(async (j) => {
  j.page.on("console", (message) => { const text = message.text(); if (!text.startsWith("[stallprobe]")) note(`${message.type()} ${text.slice(0, 1500)}`); });
  await j.s.boot();
  const bytes = workbook([{ name: "Data", cells: rowCells(Array.from({ length: rows }, (_, row) => Array.from({ length: 10 }, (_, column) => row * 10 + column))) }]);
  note(`workbook file ${bytes.length} bytes, ${rows * 10} cells: choosing`);
  await j.s.openViaPicker(bytes, "Trap.xlsx", 1, editorId);
  note("open answered");
  await j.grid("Data").waitFor({ timeout: 300_000 }).then(() => note("grid drawn"), () => note("no grid within 300 s"));
  await j.page.waitForTimeout(20_000);
  note(`grid still there: ${await j.grid("Data").isVisible()}; notices ${JSON.stringify((await j.s.notices()).slice(-4))}`);
  try {
    await j.select("Data", "B2");
    await j.editor("Data", "B2");
    await j.page.keyboard.type("7");
    await j.page.keyboard.press("Enter");
    await j.expectCells("Data", { B2: "7" }, "typing", 30_000);
    note("typing works");
  } catch (error) {
    note(`typing fails: ${String(error).slice(0, 300)}`);
  }
})("en", `probe-trap-${rows * 10}`, out).catch((error) => note(`stopped: ${String(error).slice(0, 300)}`));
clearInterval(watch);
