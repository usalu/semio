import { existsSync } from "node:fs";
import { readdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { python } from "./command-python.ts";
import { chromium, out, session, uiControl } from "./journey-kit.ts";

/** ⚖️ Opens the same stored records on two sites and compares what each one makes of them: a fresh browser profile, the
 * records written into IndexedDB under their keys, the document opened from the recent list, saved twice, then one undo and
 * one redo, each saved. A site's own two saves name what varies from save to save; the two sites are then compared byte for
 * byte with exactly that ignored, and by content. Differences are printed the moment they are found.
 * Usage: `PDF_JOURNEY_OUT=<name> repo <this file> <reference site> <new site> <archive folder> [case ...]` from the repo root.
 * @see ./export-replay-archives.py
 * @see ./compare-facts.py */
const [reference, candidate, folder, ...only] = process.argv.slice(2);
if (!reference || !candidate || !folder) throw new Error("usage: compare-reload.ts <reference site> <new site> <archive folder> [case ...]");
const root = resolve(folder);
const LOAD_BOUND_MS = Number(process.env.PDF_LOAD_BOUND_MS ?? 420_000);

type Manifest = { case: string; records: { folder: string; documentId: string; schema: string | null; generation: number | null; file: string }[]; target: { documentId: string; file: string; records: number } };
type Side = { loadMs: number | null; error?: string; pageLabel?: string; saved: Record<string, string>; notices: string[] };

const compare = (a: string, b: string) => {
  const run = Bun.spawnSync([...python, join(import.meta.dir, "compare-facts.py"), a, b]);
  if (run.exitCode !== 0) return { identical: false, equalBytes: false, equalContent: false, ignored: [] as string[], differences: [run.stderr.toString().slice(-300)] };
  return JSON.parse(run.stdout.toString()) as { identical: boolean; equalBytes: boolean; equalContent: boolean; ignored: string[]; differences: string[]; pages?: number };
};

async function load(site: string, side: string, manifest: Manifest): Promise<Side> {
  const browser = await chromium.launch({ headless: true });
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1600, height: 1000 } });
  const result: Side = { loadMs: null, saved: {}, notices: [] };
  try {
    // The records go in before the application ever runs: from a blank page of the same origin.
    const seed = new URL("/__seed", site).href;
    await context.route(seed, route => route.fulfill({ contentType: "text/html", body: "<!doctype html>" }));
    const first = await context.newPage();
    await first.goto(seed);
    const records = await Promise.all(manifest.records.map(async record => ({ key: `${record.folder}\0${record.documentId}`, schema: record.schema, generation: record.generation, archive: Buffer.from(await Bun.file(join(root, manifest.case, record.file)).arrayBuffer()).toString("base64") })));
    await first.evaluate(async records => {
      const database = await new Promise<IDBDatabase>((resolve, reject) => { const request = indexedDB.open("semio.backbone", 1); request.onupgradeneeded = () => request.result.createObjectStore("documents"); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
      const transaction = database.transaction("documents", "readwrite");
      for (const record of records) transaction.objectStore("documents").put({ archive: Uint8Array.from(atob(record.archive), letter => letter.charCodeAt(0)), ...(record.schema ? { schema: record.schema } : {}), ...(record.generation ? { generation: record.generation } : {}) }, record.key);
      await new Promise<void>((resolve, reject) => { transaction.oncomplete = () => resolve(); transaction.onabort = () => reject(transaction.error); });
      database.close();
    }, records);
    await first.close();

    const pane = await session(browser, "en-US", `compare-${manifest.case}-${side}`, undefined, { context, url: site });
    const band = pane.page.locator("[data-semio-recent-documents]");
    await band.waitFor({ state: "visible", timeout: 60_000 });
    const choices = await band.locator("select option").evaluateAll(nodes => nodes.map(node => ({ value: (node as HTMLOptionElement).value, label: (node.textContent ?? "").trim() })));
    const wanted = choices.find(choice => choice.value.includes(manifest.target.documentId)) ?? choices.find(choice => choice.label.includes(".pdf"));
    if (!wanted) throw new Error(`the document is not listed: ${JSON.stringify(choices)}`);
    const pageLabel = () => pane.page.evaluate(() => (document.querySelector('[data-ui-node-key="pdf-view-page-count"]')?.textContent ?? "").trim());
    /** ⏳️ Waits until the painted page has not changed for eight seconds; answers when it last changed. */
    const settle = async (since: number, bound: number) => {
      let held = "", changedAt = since;
      while (Date.now() - since < bound) {
        const now = JSON.stringify(await pane.canvasHash().catch(() => "")) + await pageLabel().catch(() => "");
        if (now !== held) { held = now; changedAt = Date.now(); }
        else if (Date.now() - changedAt > 8000) return changedAt;
        await pane.page.waitForTimeout(250);
      }
      return null;
    };
    const stem = wanted.label.replace(/\.pdf.*$/u, "");
    const started = Date.now();
    await band.locator("select").selectOption(wanted.value);
    await band.getByRole("button", { name: "Open", exact: true }).click();
    await pane.page.waitForFunction(name => document.title.includes(name), stem, { timeout: LOAD_BOUND_MS });
    const settled = await settle(Date.now(), LOAD_BOUND_MS);
    result.loadMs = settled === null ? null : settled - started;
    result.pageLabel = await pageLabel();
    await pane.shot(`${manifest.case}-${side}-loaded`);
    const save = async (stage: string) => { result.saved[stage] = (await pane.save(`${manifest.case}-${side}-${stage}.pdf`, 300_000)).path; };
    await save("first");
    await save("again");
    await (await uiControl(pane.page, "pdf-view-fit-page")).click().catch(() => undefined);
    for (const stage of ["undo", "redo"]) {
      const before = Date.now();
      const pressed = await pane.press(stage, true).then(String, error => String(error).slice(0, 120));
      await settle(before, 180_000);
      if (pressed.includes("Error")) result.notices.push(`${stage}: ${pressed}`);
      else await save(stage);
    }
    result.notices.push(...(await pane.notices()).slice(-6));
  } catch (error) {
    result.error = String(error).slice(0, 400);
  } finally {
    await context.close();
    await browser.close();
  }
  return result;
}

const cases = (await readdir(root, { withFileTypes: true })).filter(entry => entry.isDirectory() && existsSync(join(root, entry.name, "manifest.json")) && (!only.length || only.includes(entry.name))).map(entry => entry.name).sort();
const results: Record<string, unknown>[] = [];
let failed = 0;
const report = (name: string, line: string) => { failed++; console.log(`DIFFERENCE ${name}: ${line}`); };
for (const name of cases) {
  const manifest = await Bun.file(join(root, name, "manifest.json")).json() as Manifest;
  const sides = { reference: await load(reference, "reference", manifest), new: await load(candidate, "new", manifest) };
  const own = Object.fromEntries(Object.entries(sides).map(([side, held]) => [side, held.saved.first && held.saved.again ? compare(held.saved.first, held.saved.again) : null]));
  const stages: Record<string, unknown> = {};
  for (const [side, held] of Object.entries(sides)) {
    if (held.error) report(name, `${side} site: ${held.error}`);
    if (own[side] && !own[side].equalBytes) console.log(`NOTE ${name}: two saves on the ${side} site differ beyond dates and ids (${own[side].differences.join(", ") || "same content"}); bytes across sites are not decisive here`);
  }
  for (const stage of ["first", "undo", "redo"]) {
    const a = sides.reference.saved[stage], b = sides.new.saved[stage];
    if (!a && !b) { stages[stage] = "saved on neither site"; continue; }
    if (!a || !b) { report(name, `${stage}: saved only on the ${a ? "reference" : "new"} site`); continue; }
    const across = compare(a, b);
    stages[stage] = across;
    if (!across.equalContent) report(name, `${stage}: content differs: ${across.differences.join(", ")}`);
    else if (!across.equalBytes && own.reference?.equalBytes) report(name, `${stage}: same content, other bytes, although the reference site saves the same bytes twice`);
  }
  if (sides.reference.pageLabel !== sides.new.pageLabel) report(name, `page count in the app: ${sides.reference.pageLabel} against ${sides.new.pageLabel}`);
  const row = { case: name, records: manifest.target.records, loadMs: { reference: sides.reference.loadMs, new: sides.new.loadMs }, pages: sides.reference.pageLabel, twiceOnOneSite: own, stages, errors: [sides.reference.error, sides.new.error], notices: { reference: sides.reference.notices, new: sides.new.notices } };
  results.push(row);
  console.log(`TIMING compare ${JSON.stringify(row)}`);
  await Bun.write(join(out, "compare-reload.json"), JSON.stringify(results, null, 1));
}
console.log(`${results.length} cases compared, ${failed} differences; ${join(out, "compare-reload.json")}`);
process.exitCode = failed ? 1 : 0;
