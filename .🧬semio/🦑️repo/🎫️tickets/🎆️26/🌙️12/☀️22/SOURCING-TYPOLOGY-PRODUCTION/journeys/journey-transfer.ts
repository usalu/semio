import "./setup.ts";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { assert, runJourneys, type Browser } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { byId, stock } from "./demo-stock.ts";
import { generated } from "./setup.ts";
import { close, open, tableRows } from "./ui.ts";

/** 🚚️ Files in and out, the filters and the order of the pool, and many edits in a row, as a person does them on the published site.
 * Usage: `JOURNEY=transfer SOURCING_URL=http://127.0.0.1:6086/ bun journey-transfer.ts [en|de ...]`. */

const texts = {
  en: { more: "More filters", clear: "Clear filters", available: "Only available", none: "No object matches these filters.", id: "Id", name: "Name", added: "Journey beam", module: "Module", largest: "The largest value is reached" },
  de: { more: "Weitere Filter", clear: "Filter zurücksetzen", available: "Nur verfügbare", none: "Kein Objekt entspricht diesen Filtern.", id: "Kennung", name: "Name", added: "Journey-Träger", module: "Modul", largest: "Der größte Wert ist erreicht" },
} as const;

/** 🧾️ The cells of one CSV line, quotes resolved. */
const cells = (line: string) => [...line.matchAll(/(?:^|,)(?:"((?:[^"]|"")*)"|([^,]*))/gu)].map(match => match[1]?.replaceAll('""', '"') ?? match[2] ?? "");
const quoted = (value: string) => /[",\r\n]/u.test(value) ? `"${value.replaceAll('"', '""')}"` : value;

async function journey(browser: Browser, language: "en" | "de") {
  const editor = await open(browser, language);
  const { page, pool, curated, step, node, control, eventually, history, settle } = editor;
  const x = texts[language];
  const beam = byId("wood-beams-gl24h-100x400");
  const names = async () => (await pool().locator("tbody tr[data-row-id] td:nth-child(2)").allInnerTexts()).map(text => text.trim());
  const total = await tableRows(pool());
  const download = async (key: string) => {
    const [file] = await Promise.all([page.waitForEvent("download", { timeout: 60_000 }), node(key).click()]);
    const path = join(generated, `${language}-${file.suggestedFilename()}`);
    await file.saveAs(path);
    return { name: file.suggestedFilename(), path, bytes: await readFile(path) };
  };
  const upload = async (path: string) => {
    const chooser = page.waitForEvent("filechooser", { timeout: 20_000 });
    await node("sourcing-pool-import").click();
    await (await chooser).setFiles(path);
  };
  const filter = async (key: string, value: string) => { const input = await control(key); await input.fill(value); await input.press("Enter"); await settle(800); };
  const edited = stock.find(row => row.availability >= 12)!;
  const plus = () => editor.row(edited.id).getByRole("button", { name: new RegExp(`^${editor.t.increase}`, "u") }).first();
  const curatedCount = async () => (await curated().locator("tbody tr[data-row-id]").count()) === 0 ? 0 : Number(await curated().locator(`tbody tr[data-row-id="${edited.id}"]`).getByRole("spinbutton").first().inputValue().catch(() => "0"));

  await step("twelve edits in a row all arrive, and undo takes them back one by one", async () => {
    const before = await curatedCount();
    const started = Date.now(), times: number[] = [];
    for (let turn = 1; turn <= 12; turn++) {
      const at = Date.now();
      await plus().click();
      await eventually(async () => assert.equal(await curatedCount(), before + turn), 30_000);
      times.push(Date.now() - at);
    }
    for (let turn = 11; turn >= 9; turn--) { await history("ControlOrMeta+z"); await eventually(async () => assert.equal(await curatedCount(), before + turn), 30_000); }
    return { times, totalMs: Date.now() - started };
  });
  await step("a count stops at the availability, and the disabled plus says so", async () => {
    for (let turn = 0; turn < edited.availability && await plus().isEnabled(); turn++) { await plus().click(); await settle(300); }
    await eventually(async () => assert.equal(await curatedCount(), edited.availability, "the count does not end at the availability"), 30_000);
    await eventually(async () => assert.ok(await plus().isDisabled(), "the plus stays enabled above the availability"));
    const said = `${await plus().getAttribute("title")} | ${await plus().getAttribute("aria-description")}`;
    assert.ok(said.includes(`${x.largest}: ${edited.availability}`), `the disabled plus does not say why: ${said}`);
    return { availability: edited.availability, said };
  });
  await step("search, range, switch, empty result and clear", async () => {
    await filter("sourcing-filter-query", "glulam 100");
    const found = await tableRows(pool());
    assert.ok(found > 0 && found < total, `${found} of ${total}`);
    await filter("sourcing-filter-query", "");
    await eventually(async () => assert.equal(await tableRows(pool()), total));
    await node("sourcing-filter-more-switch").click();
    await eventually(async () => assert.ok(await node("sourcing-filter-lengthMin").count() > 0));
    await filter("sourcing-filter-lengthMin", "4");
    await eventually(async () => assert.ok(await tableRows(pool()) < total));
    const long = await tableRows(pool());
    await filter("sourcing-filter-lengthMin", "4000");
    await eventually(async () => assert.ok((await pool().innerText()).includes(x.none)), 20_000);
    await node("sourcing-filter-clear").click();
    await eventually(async () => assert.equal(await tableRows(pool()), total));
    return { total, found, long };
  });
  await step("slash focuses the search field with its text selected, Escape returns to the table, and a slash typed in the field stays a character", async () => {
    const field = await control("sourcing-filter-query");
    const inField = () => field.evaluate(element => element === document.activeElement);
    const inTable = () => page.evaluate(() => document.activeElement?.closest("table") != null);
    const selected = () => field.evaluate(element => { const input = element as HTMLInputElement; return { value: input.value, start: input.selectionStart, end: input.selectionEnd }; });
    await filter("sourcing-filter-query", "glulam");
    await editor.row(beam.id).focus();
    await eventually(async () => assert.ok(await inTable(), "the focus is not in the table before the shortcut"));
    await page.keyboard.press("/");
    await eventually(async () => assert.ok(await inField(), "slash did not focus the search field"), 10_000);
    assert.deepEqual(await selected(), { value: "glulam", start: 0, end: 6 }, "the search text is not selected");
    await page.keyboard.type("kvh/");
    assert.equal((await selected()).value, "kvh/", "a slash typed in the field is not a character");
    assert.ok(await inField(), "typing a slash moved the focus away from the field");
    await page.keyboard.press("Escape");
    await eventually(async () => assert.ok(await inTable(), "Escape did not give the focus back to the table"), 10_000);
    await filter("sourcing-filter-query", "");
    await eventually(async () => assert.equal(await tableRows(pool()), total));
    return { focusedBySlash: true };
  });
  await step("the name header sorts both ways", async () => {
    const header = pool().getByRole("columnheader").filter({ hasText: x.name }).first();
    const press = async () => { const button = header.getByRole("button"); await ((await button.count()) > 0 ? button.first() : header).click(); await settle(1200); };
    const first = await names();
    await press();
    const ascending = await names();
    await press();
    const descending = await names();
    assert.notDeepEqual(ascending, descending);
    assert.notDeepEqual([first, ascending], [descending, descending]);
    return { ascending: ascending.slice(0, 3), descending: descending.slice(0, 3) };
  });
  const exported = async () => {
    const file = await download("sourcing-pool-export");
    const lines = file.bytes.toString("utf8").replace(/^\ufeff/u, "").trimEnd().split(/\r?\n/u);
    assert.equal(lines.length, total + 1, "one line per object below the header");
    const header = cells(lines[0]!), row = cells(lines[1]!);
    assert.equal(header[0], x.id, "the first column names the object");
    assert.notEqual(row[0], "", "the exported row has no id");
    return { file, lines, header, row };
  };
  const importRow = async (lines: string[], row: string[], label: string) => {
    const path = join(generated, `${language}-${label}.csv`);
    await writeFile(path, `\ufeff${lines[0]}\r\n${row.map(quoted).join(",")}\r\n`);
    await upload(path);
  };
  await step("a row of the exported stock that keeps its id and changes its name renames that object, one undo takes the old name back", async () => {
    const { header, row, lines } = await exported();
    const old = row[header.indexOf(x.name)]!;
    row[header.indexOf(x.name)] = x.added;
    await importRow(lines, row, "rename");
    await filter("sourcing-filter-query", x.added);
    try { await eventually(async () => assert.deepEqual(await names(), [x.added], "the object keeps its old name"), 60_000); } finally { await filter("sourcing-filter-query", ""); }
    await eventually(async () => assert.equal(await tableRows(pool()), total, "a changed row of a stocked object must not add one"));
    await history("ControlOrMeta+z");
    await filter("sourcing-filter-query", old);
    await eventually(async () => assert.ok((await names()).includes(old), "undo did not bring the old name back"), 30_000);
    await filter("sourcing-filter-query", "");
    return { old };
  });
  await step("a row without an id comes back as one more object, one undo removes it", async () => {
    const { file, header, row, lines } = await exported();
    row[0] = "";
    row[header.indexOf(x.name)] = x.added;
    await importRow(lines, row, "import");
    await eventually(async () => assert.equal(await tableRows(pool()), total + 1), 60_000);
    await filter("sourcing-filter-query", x.added);
    try { await eventually(async () => assert.deepEqual(await names(), [x.added])); await editor.shot("imported"); } finally { await filter("sourcing-filter-query", ""); }
    await history("ControlOrMeta+z");
    await eventually(async () => assert.equal(await tableRows(pool()), total), 30_000);
    return { file: file.name, columns: header.length };
  });
  await step("a table without valid rows changes nothing and says why", async () => {
    const path = join(generated, `${language}-refused.csv`);
    await writeFile(path, `${x.name},${x.module}\r\nX,unknown\r\n`);
    const before = await page.locator("body").innerText();
    await upload(path);
    let said = "";
    await eventually(async () => { said = (await page.locator("body").innerText()).split("\n").filter(line => line.trim() !== "" && !before.includes(line)).join(" | "); assert.notEqual(said, ""); }, 30_000);
    assert.equal(await tableRows(pool()), total);
    return { said };
  });
  await step("the curated list leaves as CSV and as a model", async () => {
    const table = await download("sourcing-curated-export-csv"), model = await download("sourcing-curated-export-model");
    const lines = table.bytes.toString("utf8").replace(/^\ufeff/u, "").trimEnd().split(/\r?\n/u);
    assert.equal(lines.length, 1 + await curated().locator("tbody tr[data-row-id]").count());
    assert.equal(model.bytes.subarray(0, 4).toString("latin1"), "glTF");
    assert.equal(model.bytes.readUInt32LE(8), model.bytes.length, "the GLB states its own length");
    return { table: table.name, model: model.name, bytes: model.bytes.length };
  });
  await close(editor);
}

await runJourneys("transfer", journey);
