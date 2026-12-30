import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";
import { exerciseStockCsv, inspectStockCsv } from "./pages-stock-csv.mjs";

const fixture = JSON.parse(await readFile(new URL("./pages-stock-csv-fixture.json", import.meta.url), "utf8"));
const encode = records => Buffer.from("\uFEFF" + records.map(row => row.map(cell => /[",\r\n]/u.test(cell) ? '"' + cell.replaceAll('"', '""') + '"' : cell).join(",")).join("\r\n") + "\r\n");

for (const { locale, records, id, availability, filename } of Object.values(fixture)) {
  test(`counts logical stock records in ${locale}`, () => {
    const bytes = encode(records);
    assert.deepEqual(inspectStockCsv(bytes, locale), { filename, bytes: bytes.byteLength, lines: records.length - 1, id, availability });
  });
}
test("rejects a row whose cells do not cover the localized header", () => {
  const [header, row] = fixture.en.records;
  assert.throws(() => inspectStockCsv(encode([header, row.slice(0, -1)]), fixture.en.locale), /match its header/);
});
test("rejects numeric spellings that are not exported quantities", () => {
  const [header, row] = fixture.en.records;
  assert.throws(() => inspectStockCsv(encode([header, [...row.slice(0, 4), "1e2", row[5]]]), fixture.en.locale), /invalid seeded row/);
});

const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));

async function stockPage(t, { retainUpdate = true, persistRefusal = false } = {}) {
  await mkdir(generated, { recursive: true });
  const dir = await mkdtemp(join(generated, "stock-reload-"));
  t.after(() => rm(dir, { recursive: true, force: true }));
  const path = join(dir, "stock.csv");
  const { records, availability, filename, locale } = fixture.en;
  const [header, seed, ...remaining] = records;
  const column = header.indexOf("Availability");
  const seen = [];
  let active = availability, stored = availability, visible = true;
  let booted = true;
  const filechooser = {
    async setFiles({ buffer }) {
      if (buffer.toString().includes(",invalid")) {
        if (persistRefusal) stored = 88;
        return;
      }
      active = availability === 17 ? 18 : 17;
      if (retainUpdate) stored = active;
    },
  };
  const page = {
    async reload() {
      seen.push("reload");
      active = stored;
      visible = false;
      booted = false;
    },
    getByRole(role) {
      if (role === "tab") return {
        async click() { throw new Error("Desktop Pool has no focus tab while the document opens"); },
        filter() { return this; },
      };
      return {
        async isVisible() { return visible; },
        filter() { return this; },
        or() { return this; },
        first() { return this; },
        async waitFor() {
          if (!booted) { booted = true; visible = true; }
        },
        getByRole(_, { name }) {
          return {
            async waitFor() {},
            async click() { assert.ok(visible); seen.push(name); },
          };
        },
      };
    },
    locator() { return { async count() { return 0; } }; },
    async waitForTimeout() {},
    getByText() { return { filter: () => ({ first: () => ({ async waitFor() {} }) }) }; },
    waitForEvent(event) {
      if (event === "filechooser") return Promise.resolve(filechooser);
      return Promise.resolve({
        suggestedFilename: () => filename,
        async path() {
          const row = [...seed];
          row[column] = String(active);
          await writeFile(path, encode([header, row, ...remaining]));
          return path;
        },
      });
    },
  };
  return { page, locale, availability, seen };
}

test("persists stock across a document reload after an invalid import", async t => {
  const { page, locale, availability, seen } = await stockPage(t);
  const proof = await exerciseStockCsv(page, locale, true);
  assert.equal(proof.availability, availability === 17 ? 18 : 17);
  assert.equal(proof.persisted, true);
  assert.deepEqual(seen, ["Export stock", "Import stock", "Export stock", "Import stock", "Export stock", "reload", "Export stock"]);
});

test("rejects transient Stock edits and invalid rows that alter persisted data", async t => {
  for (const options of [{ retainUpdate: false }, { persistRefusal: true }]) {
    const { page, locale } = await stockPage(t, options);
    await assert.rejects(exerciseStockCsv(page, locale, true), /persisted stock after reload/u);
  }
});
