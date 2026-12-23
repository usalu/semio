/** 🔬️ A large workbook on the final component: guest memory and notices after opening, after one edit, after saving and after a reload; the whole console with
 * times and full stacks (for resolving wasm frames against the raw component). Usage: `bun probe-memory.ts rows` (10 columns). */
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { editorId, inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

const rows = Number(process.argv[2]);
const out = join(import.meta.dir, `../🗑️generated/pane/memory-${rows * 10}`);
mkdirSync(out, { recursive: true });
const log = join(out, "console.log");
writeFileSync(log, "");
const started = Date.now();
const note = (line: string) => appendFileSync(log, `${((Date.now() - started) / 1000).toFixed(1)}s ${line}\n`);
const say = (line: string) => (note(`[probe] ${line}`), console.log(`[probe] ${rows * 10} ${line}`));

await inBrowser(async (j) => {
  j.page.on("console", (message) => { const text = message.text(); if (!text.startsWith("[stallprobe]")) note(`${message.type()} ${text.slice(0, 20_000)}`); });
  await j.page.route(/(shard-worker|semio_hub_stdio_office_xlsx_prototype_component)\.js/u, async (route) => {
    const response = await route.fetch();
    await route.fulfill({ response, body: `Error.stackTraceLimit = 100;\n${(await response.text()).replace("memory0 = exports1.memory;", "memory0 = exports1.memory; globalThis.__guestMemory = memory0;")}` });
  });
  const phase = async (name: string) => {
    const held: string[] = [];
    for (const worker of j.page.workers()) {
      const bytes = await worker.evaluate(() => (globalThis as unknown as { __guestMemory?: WebAssembly.Memory }).__guestMemory?.buffer.byteLength ?? null).catch(() => null);
      if (bytes !== null) held.push((bytes / 1_048_576).toFixed(1));
    }
    say(`${name}: guest MiB ${held.join(", ") || "none"}; grid ${await j.grid("Data").isVisible()}; notices ${JSON.stringify((await j.s.notices()).slice(-3))}`);
    await j.shot(name.replaceAll(" ", "-"));
  };
  await j.s.boot();
  const bytes = workbook([{ name: "Data", cells: rowCells(Array.from({ length: rows }, (_, row) => Array.from({ length: 10 }, (_, column) => row * 10 + column))) }]);
  await phase("after boot");
  const opened = await j.s.openViaPicker(bytes, "Large.xlsx", 1, editorId);
  await j.grid("Data").waitFor({ timeout: 120_000 }).then(() => say(`grid after ${Math.round(performance.now() - opened.chosenAt)} ms`), () => say("no grid within 120 s"));
  await j.page.waitForTimeout(10_000);
  await phase("after open");
  if (!(await j.grid("Data").isVisible())) return;
  await j.type("Data", "B2", "7").then(() => say("edit shown"), (error) => say(`edit failed: ${String(error).slice(0, 200)}`));
  await phase("after edit");
  await j.s.download(async () => { await j.s.clickAction("saveArtifactFile"); }, join(out, "saved.xlsx"), 90_000).then((result) => say(result.ok ? "saved" : `no save: ${JSON.stringify(result.notes)}`), (error) => say(`save failed: ${String(error).slice(0, 200)}`));
  await phase("after save");
  await j.page.reload();
  await j.grid("Data").waitFor({ timeout: 20_000 }).catch(() => say("the opened workbook is not restored within 20 s of the reload"));
  await j.page.waitForTimeout(10_000);
  await phase("after reload");
})("en", `memory-${rows * 10}`, out).catch((error) => say(`stopped: ${String(error).slice(0, 300)}`));

if (existsSync(join(out, "saved.xlsx")))
  await inBrowser(async (j) => {
    j.page.on("console", (message) => { const text = message.text(); if (!text.startsWith("[stallprobe]")) note(`again ${message.type()} ${text.slice(0, 20_000)}`); });
    await j.s.boot();
    await j.s.openViaPicker(new Uint8Array(readFileSync(join(out, "saved.xlsx"))), "Large.xlsx", 1, editorId);
    await j.grid("Data").waitFor({ timeout: 120_000 });
    await j.expectCells("Data", { B2: "7" }, "the saved edit", 30_000);
    say(`closed and opened again: B2 reads 7; notices ${JSON.stringify((await j.s.notices()).slice(-2))}`);
  })("en", `memory-again-${rows * 10}`, out).catch((error) => say(`open again: ${String(error).slice(0, 300)}`));
