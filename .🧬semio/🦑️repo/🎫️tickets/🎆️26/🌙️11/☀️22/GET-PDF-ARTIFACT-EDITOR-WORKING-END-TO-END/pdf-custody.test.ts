import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./pdf-custody-cases.json";
import { pdfCustodyNames, retainedPdfCustody, validatePdfCustody } from "./pdf-custody.ts";

test("retained compiler custody matches the consumer roster and SQLite", () => {
 const db = new Database(":memory:");
 try { for (const row of cases) {
  const receipt = retainedPdfCustody("/capture", "a".repeat(64), pdfCustodyNames.map(name => ({ name, sha256: "b".repeat(64) })));
  if (row.change === "missing") receipt.files.pop();
  if (row.change === "duplicate") receipt.files[0] = receipt.files[1]!;
  if (row.change === "extra") receipt.files.push({ name: "other.wasm", sha256: "b".repeat(64) });
  if (row.change === "unfinished") receipt.state = "partial" as "complete";
  if (row.change === "digest") receipt.files[0]!.sha256 = "bad";
  if (row.change === "observation") receipt.observationSha256 = "bad";
  const input = JSON.stringify({ receipt, names: pdfCustodyNames });
  const oracle = db.query(`SELECT json_extract(?1,'$.receipt.state')='complete' AND length(json_extract(?1,'$.receipt.observationSha256'))=64 AND (SELECT count(*) FROM json_each(?1,'$.receipt.files'))=6 AND NOT EXISTS (SELECT 1 FROM json_each(?1,'$.names') n WHERE (SELECT count(*) FROM json_each(?1,'$.receipt.files') f WHERE json_extract(f.value,'$.name')=n.value)<>1) AND NOT EXISTS (SELECT 1 FROM json_each(?1,'$.receipt.files') f WHERE length(json_extract(f.value,'$.sha256'))<>64) AS ok`).get(input) as { ok:number };
  expect(Boolean(oracle.ok), row.change).toBe(row.accepted);
  let valid = true; try { validatePdfCustody(receipt); } catch { valid = false; }
  expect(valid, row.change).toBe(row.accepted);
 }} finally { db.close(); }
});

test("the four-component observer roster remains distinguishable from compiler provenance", () => {
 const files = pdfCustodyNames.slice(0, 4).map(name => ({ name, sha256: "c".repeat(64) }));
 const receipt = { version: 1, state: "complete", cargoFinished: "prototype", files };
 expect(validatePdfCustody(receipt)).toEqual(files);
 expect("observationSha256" in receipt).toBe(false);
});
