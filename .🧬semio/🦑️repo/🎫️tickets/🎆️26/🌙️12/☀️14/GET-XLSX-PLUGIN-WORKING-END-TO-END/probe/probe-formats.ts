/** 🔬️ Opening, editing and saving .xlsm, .xltx and .xltm, and what is said about .xlsb, a password-protected and a damaged workbook. Usage: `bun probe-formats.ts en|de` */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { editorId, inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook, type Locale } from "../xlsx-user-workbook.ts";
import { root } from "../xlsx-window-model-harness.ts";

const locale = process.argv[2] as Locale;
const out = join(import.meta.dir, `../🗑️generated/pane/formats-${locale}`);
const python = join(root, ".venv/bin/python");
mkdirSync(out, { recursive: true });
writeFileSync(join(out, "plain.xlsx"), workbook([{ name: "Data", cells: rowCells([["name", "qty"], ["apple", 3]]) }]));
const run = (...args: string[]) => {
  const done = spawnSync(python, ["-I", join(import.meta.dir, "../xlsx-feature-formats.py"), ...args], { encoding: "utf8" });
  assert.equal(done.status, 0, done.stderr);
  return done.stdout.trim();
};
run("make", join(out, "plain.xlsx"), out);

for (const file of ["book.xlsm", "book.xltx", "book.xltm", "book.xlsb", "secret.xlsx", "damaged.xlsx"]) {
  await inBrowser(async (j) => {
    j.page.on("console", (message) => { if (message.text().includes("[os-shell]") && /open|import/u.test(message.text())) console.log(`[probe] ${locale} ${file} console: ${message.text().slice(0, 300)}`); });
    await j.s.boot();
    const bytes = new Uint8Array(readFileSync(join(out, file)));
    await j.s.openViaPicker(bytes, file, 1, editorId);
    await j.page.waitForTimeout(6_000);
    const notices = (await j.s.notices()).slice(-2);
    console.log(`[probe] ${locale} ${file}: grid ${await j.grid("Data").isVisible()}; notices ${JSON.stringify(notices)}`);
    await j.shot(file);
    if (!(await j.grid("Data").isVisible())) return;
    await j.type("Data", "B2", "4");
    const saved = join(out, `saved-${file}`);
    const result = await j.s.download(async () => { await j.s.clickAction("saveArtifactFile"); }, saved, 90_000);
    console.log(`[probe] ${locale} ${file}: ${result.ok ? `saved as ${result.name}; ${run("compare", join(out, file), saved)}` : `no save: ${JSON.stringify(result.notes)}`}`);
  })(locale, `formats-${file}`, join(out, file.replace(".", "-"))).catch((error) => console.log(`[probe] ${locale} ${file} stopped: ${String(error).slice(0, 300)}`));
}
