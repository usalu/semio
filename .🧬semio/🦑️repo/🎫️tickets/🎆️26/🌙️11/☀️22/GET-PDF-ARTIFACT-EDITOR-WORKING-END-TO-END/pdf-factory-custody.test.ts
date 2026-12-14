import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { providerCaptureSelection, retainedPdfCustody, validatePdfFactoryCustody } from "./pdf-custody.ts";
import fixture from "./pdf-factory-custody.json" with { type: "json" };

test("factory capture selects and binds the exact three PDF deployables", () => {
  using db = new Database(":memory:");
  const statement = db.query(`SELECT value FROM json_each(?1) ORDER BY key`);
  const oracle = (rows: readonly string[]) => (statement.all(JSON.stringify(rows)) as { value: string }[]).map(row => row.value);
  const selection = providerCaptureSelection([fixture.flag]);
  expect(selection.packages).toEqual(oracle(fixture.packages));
  expect(selection.factories).toBe(true);
  const hashes = fixture.packages.map((name, index) => ({ name: `${name.replaceAll("-", "_")}.wasm`, sha256: String(index).repeat(64) }));
  const custody = retainedPdfCustody("factory-capture", "a".repeat(64), hashes);
  expect(validatePdfFactoryCustody(custody)).toEqual(hashes);
  for (const files of [hashes.slice(1), [...hashes.slice(1), hashes.at(-1)!], [...hashes, { name: "semio_hub_stdio_pdf_component.wasm", sha256: "f".repeat(64) }]]) {
    expect(() => validatePdfFactoryCustody({ ...custody, files })).toThrow();
  }
});
