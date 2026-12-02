import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { root, session } from "./e2e-harness.ts";
import { oracle, workbook } from "./e2e-workbook.ts";

const [serve, expectedComponentHash] = process.argv.slice(2);
assert.ok(serve, "Expected the URL of a shell serving the current Office component");
if (expectedComponentHash) assert.match(expectedComponentHash, /^[a-f0-9]{64}$/u);
const fixture = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-cache");
const input = await Bun.file(join(fixture, "📊️workbook.xlsx")).bytes();
const expected = await Bun.file(join(fixture, "🔣️.json")).json() as Record<string, Record<string, unknown>>;
const scenarios = [
  { id: "unrelated_edit", cell: "E1", entered: "11", recalculate: false },
  { id: "dependency_edit", cell: "A2", entered: "5", recalculate: true },
];

async function componentDigest(url: string) {
  const response = await fetch(url, { signal: AbortSignal.timeout(90_000) });
  assert.ok(response.ok && response.body, `Could not read the Office component at ${url}`);
  const digest = createHash("sha256");
  for await (const chunk of response.body) digest.update(chunk);
  return digest.digest("hex");
}

for (const scenario of scenarios) {
  const out = join(import.meta.dir, "🗑️generated", "e2e", "formula-cache");
  const s = await session("en", serve, out, {channel: "chromium", args: ["--disable-gpu"]});
  const componentUrls = new Set<string>();
  if (expectedComponentHash) {
    s.page.on("response", response => {
      if (/stdio[-_]office/iu.test(response.url()) && /\.core\.wasm(?:\?|$)/u.test(response.url())) {
        componentUrls.add(response.url());
      }
    });
  }
  try {
    await s.boot();
    assert.ok(s.verdicts.every(verdict => verdict.status === "pass"));
    const opened = await s.openViaPicker(input, "Imported formulas.xlsx");
    assert.ok(opened.opened.length, JSON.stringify(opened.notes));
    if (expectedComponentHash) {
      const observed = await Promise.all([...componentUrls].map(componentDigest));
      assert.ok(observed.includes(expectedComponentHash), `Office component digest did not match. Observed ${JSON.stringify(observed)}`);
    }
    const editor = workbook(s);
    assert.ok(await editor.setCell("Data", scenario.cell, scenario.entered));
    const path = join(out, `${scenario.id}.xlsx`);
    const saved = await s.download(() => s.clickAction("saveArtifactFile"), path);
    assert.ok(saved.ok, JSON.stringify(saved.notes));
    const { sheets, calcPr } = oracle(path);
    const cells = sheets.Data.cells;
    for (const [address, value] of Object.entries(expected[scenario.id])) {
      assert.equal(cells[address]?.cached, value, `${scenario.id} Data!${address}`);
    }
    assert.equal(cells.B1.value, "=MEDIAN(A1:A3)");
    assert.equal(cells.C1.value, "=Source+1");
    const calculationFlag = scenario.recalculate ? "(?:1|true)" : "(?:0|false)";
    assert.match(calcPr ?? "", new RegExp(`fullCalcOnLoad\\s*=\\s*["']${calculationFlag}["']`, "u"));
    assert.deepEqual(s.faults, []);
    console.log(`XLSX browser ${scenario.id} preserved formulas and saved the expected caches and calculation settings`);
  } catch (error) {
    await s.shot(scenario.id + "-failed");
    throw error;
  } finally {
    await s.browser.close();
  }
}
