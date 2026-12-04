import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { oldPdfDigests, pdfExportNames, selectPdfAssembly, verifySelectedSources } from "./pdf-export-custody.ts";
import cases from "./pdf-export-custody-cases.json";

const stamp = { dev: "1", ino: "2", size: "3", mtimeNs: "4", ctimeNs: "5" };
const entry = (name: string, sha256 = "a".repeat(64)) => ({ name, sha256, stamp });
const receipt = (files: ReturnType<typeof entry>[]) => ({ version: 1, state: "complete", cargoFinished: "prototype", log: "/log", target: "/target", files });

test("PDF export assembly accepts only the exact independently receipted rosters", () => {
 const db = new Database(":memory:");
 try { for (const row of cases) {
  const old = receipt([entry(pdfExportNames.umbrella), entry(pdfExportNames.editor), ...Object.entries(oldPdfDigests).map(([name, hash]) => entry(name, hash))]);
  const fresh = receipt([entry(pdfExportNames.umbrella, "b".repeat(64)), entry(pdfExportNames.editor, "c".repeat(64))]);
  if (row.change === "missing-old") old.files.pop();
  if (row.change === "extra-new") fresh.files.push(entry("other.wasm"));
  if (row.change === "wrong-old") old.files.find(file => file.name === pdfExportNames.viewer)!.sha256 = "f".repeat(64);
  if (row.change === "duplicate-new") fresh.files[0] = fresh.files[1]!;
  if (row.change === "unfinished") fresh.state = "partial";
  if (row.change === "stale-new") fresh.files.find(file => file.name === pdfExportNames.editor)!.sha256 = old.files.find(file => file.name === pdfExportNames.editor)!.sha256;
  const input = JSON.stringify({ old, fresh, expected: oldPdfDigests, oldNames: Object.values(pdfExportNames), freshNames: [pdfExportNames.umbrella, pdfExportNames.editor] });
  const oracle = db.query(`SELECT json_extract(?1,'$.old.state')='complete' AND json_extract(?1,'$.fresh.state')='complete'
   AND (SELECT count(*) FROM json_each(?1,'$.old.files'))=4 AND (SELECT count(*) FROM json_each(?1,'$.fresh.files'))=2
   AND NOT EXISTS (SELECT 1 FROM json_each(?1,'$.oldNames') n WHERE (SELECT count(*) FROM json_each(?1,'$.old.files') f WHERE json_extract(f.value,'$.name')=n.value)<>1)
   AND NOT EXISTS (SELECT 1 FROM json_each(?1,'$.freshNames') n WHERE (SELECT count(*) FROM json_each(?1,'$.fresh.files') f WHERE json_extract(f.value,'$.name')=n.value)<>1)
   AND NOT EXISTS (SELECT 1 FROM json_each(?1,'$.fresh.files') f JOIN json_each(?1,'$.old.files') o ON json_extract(f.value,'$.name')=json_extract(o.value,'$.name') WHERE json_extract(f.value,'$.sha256')=json_extract(o.value,'$.sha256'))
   AND NOT EXISTS (SELECT 1 FROM json_each(?1,'$.expected') e WHERE (SELECT json_extract(f.value,'$.sha256') FROM json_each(?1,'$.old.files') f WHERE json_extract(f.value,'$.name')=e.key) IS NOT e.value) AS accepted`).get(input) as { accepted: number };
  expect(Boolean(oracle.accepted),row.name).toBe(row.accepted);
  let accepted=true;try { selectPdfAssembly(old, fresh); } catch { accepted=false; }
  expect(accepted,row.name).toBe(row.accepted);
 }} finally { db.close(); }
});

test("the prior observed custody receipt names the preserved exact shards", async () => {
 const directory=join(import.meta.dir,"🗑️generated/pdf-custody-uQsOXQ"), old=JSON.parse(await readFile(join(directory,"receipt.json"),"utf8"));
 const fresh=receipt([entry(pdfExportNames.umbrella),entry(pdfExportNames.editor)]);
 const selected=selectPdfAssembly(old,fresh).filter(row=>row.from==="old");
 await verifySelectedSources(directory,selected);
 expect(selected.map(row=>row.name).sort()).toEqual(Object.keys(oldPdfDigests).sort());
});
