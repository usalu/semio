import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { csvParseRows } from "d3-dsv";
import { verifySavedChange } from "./pages-details.mjs";

const words = {
  "en-US": { button: "Export stock", importButton: "Import stock", title: "Glulam GL24h 100 × 400", filename: "stock.csv", header: "Id,Name,Module,Typology,", availability: "Availability", updated: "Updated: 1", refused: "Rows refused: 1" },
  "de-DE": { button: "Bestand exportieren", importButton: "Bestand importieren", title: "BSH GL24h 100 × 400", filename: "bestand.csv", header: "Kennung,Name,Modul,Typologie,", availability: "Verfügbarkeit", updated: "Aktualisiert: 1", refused: "Zeilen abgelehnt: 1" },
};

/** 📑️ Reads the seeded row from the actual localized export, including quoted multiline fields. */
export function inspectStockCsv(bytes, locale) {
  const language = words[locale];
  assert.ok(language, "Unknown Sourcing locale");
  const text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  const [header, ...rows] = csvParseRows(text);
  assert.ok(text.startsWith(language.header), "Unexpected stock CSV header");
  assert.ok(header && rows.length > 0 && rows.every(row => row.length === header.length), "Stock CSV records must match its header");
  const availabilityColumn = header.indexOf(language.availability);
  assert.ok(availabilityColumn >= 0, "Stock CSV omits availability");
  const row = rows.find(row => row[1] === language.title);
  assert.ok(row, "Stock CSV omits the seeded stock");
  const quantity = row[availabilityColumn];
  const availability = Number(quantity);
  assert.ok(row[0] && /^[0-9]+$/u.test(quantity) && Number.isSafeInteger(availability), "Stock CSV has an invalid seeded row");
  return { filename: language.filename, bytes: bytes.byteLength, lines: rows.length, id: row[0], availability };
}

async function downloadStock(page, pool, locale) {
  const language = words[locale];
  const button = pool.getByRole("button", { name: language.button, exact: true });
  await button.waitFor({ timeout: 8000 });
  const [download] = await Promise.all([page.waitForEvent("download", { timeout: 25_000 }), button.click()]);
  assert.equal(download.suggestedFilename(), language.filename);
  const bytes = await readFile(await download.path());
  return inspectStockCsv(bytes, locale);
}

async function importAvailability(page, pool, language, id, availability, notice) {
  const button = pool.getByRole("button", { name: language.importButton, exact: true });
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 15_000 }), button.click()]);
  const escapedId = id.replaceAll('"', '""');
  const csv = language.header.split(",", 1)[0] + "," + language.availability + "\r\n" + '"' + escapedId + '",' + availability + "\r\n";
  await chooser.setFiles({ name: "stock-edit.csv", mimeType: "text/csv", buffer: Buffer.from(csv) });
  await page.getByText(notice, { exact: false }).filter({ visible: true }).first().waitFor({ timeout: 25_000 });
}

/** 📤️ Verifies the localized stock export and optionally edits stock through the real file picker. */
export async function exerciseStockCsv(page, locale, roundTrip = false) {
  const language = words[locale];
  assert.ok(language, "Unknown Sourcing locale");
  const openPool = async () => {
    const pool = page.getByRole("tabpanel", { name: "Pool", exact: true });
    const tab = page.getByRole("tab", { name: "Pool", exact: true });
    await pool.filter({ visible: true }).or(tab.filter({ visible: true })).first().waitFor({ timeout: 20_000 });
    if (!await pool.isVisible()) await tab.click({ timeout: 8000 });
    return pool;
  };
  const pool = await openPool();
  const { filename, bytes, lines, id, availability } = await downloadStock(page, pool, locale);
  if (!roundTrip) return { filename, bytes, lines };
  const expected = availability === 17 ? 18 : 17;
  const verifyQuantity = async () => assert.equal((await downloadStock(page, pool, locale)).availability, expected);
  await verifySavedChange(page, () => importAvailability(page, pool, language, id, expected, language.updated), verifyQuantity);
  await importAvailability(page, pool, language, id, "invalid", language.refused);
  await verifyQuantity();
  await page.reload({ waitUntil: "domcontentloaded" });
  const restored = await downloadStock(page, await openPool(), locale);
  assert.equal(restored.id, id, "The same seeded item must be exported after reload");
  assert.equal(restored.availability, expected, "The persisted stock after reload must match the accepted quantity");
  return { filename, bytes, lines, availability: expected, invalidRowRefused: true, persisted: true };
}
