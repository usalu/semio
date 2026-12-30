import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdtemp, mkdir, writeFile, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { createHash } from "node:crypto";
import { digest, guestLawTestName, requireGuestLawEvidence, validateRelease } from "./validate-release-receipt.ts";
import guestLawCases from "./guest-law-evidence.json" with { type: "json" };

for (const row of guestLawCases) test(row.name, () => {
  const check = () => requireGuestLawEvidence(row.lines);
  if (row.valid) expect(check).not.toThrow();
  else expect(check).toThrow();
  using database = new Database(":memory:");
  const oracle = database.query(`
    SELECT count(*) FILTER (WHERE value = ?2) = 1
      AND count(*) FILTER (WHERE value LIKE 'test result: %') = 1
      AND count(*) FILTER (WHERE value LIKE 'test result: ok. 1 passed; 0 failed;%') = 1 AS valid
    FROM json_each(?1)
  `);
  expect(oracle.get(JSON.stringify(row.lines), `test ${guestLawTestName} ... ok`)).toEqual({ valid: Number(row.valid) });
});

test("release admission rejects missing, tampered, ambiguous and wrong-profile evidence", async () => {
  const root = await mkdtemp(resolve(import.meta.dir, "🗑️generated", "receipt-test-"));
  try {
    const target = join(root, "target"), output = join(target, "wasm32-wasip2", "release");
    await mkdir(output, { recursive: true });
    const names = Array.from({length: 6}, (_, i) => `component_${i}.wasm`);
    const strings = names.map(name => join(output, name));
    const hash = createHash("sha256").update("artifact").digest("hex");
    for (const path of strings) await writeFile(path, "artifact");
    const units = strings.map((path, i) => ({message: {filenames: [path], target: {name: names[i]!.slice(0, -5)}}, artifacts: [{path: i, sha256: hash}]}));
    const receipt = {schema: "semio.cargo.provenance-receipt/v1", status: 0, cancelled: false, strings, units: [...units]};
    const path = join(root, "capture.json"), receiptPath = path + ".receipt.json";
    const command = ["build", "--target", "wasm32-wasip2", "--profile", "release", ...names.flatMap(name => ["-p", name.slice(0, -5).replaceAll("_", "-")])];
    const capture = {schema: "semio.cargo.capture/v1", version: 1, exit: {status: 0, capacity: "none", signal: null}, observation: {}, graph: null, receipt: {path: receiptPath, sha256: ""}, command};
    const write = async () => { await writeFile(receiptPath, JSON.stringify(receipt)); capture.receipt.sha256 = await digest(receiptPath); await writeFile(path, JSON.stringify(capture)); };
    const held = {status: 0, target, capture: path};
    await write();
    expect(await validateRelease(path, held, names)).toBe(output);
    await writeFile(receiptPath, JSON.stringify({ ...receipt, status: 1 }));
    await expect(validateRelease(path, held, names)).rejects.toThrow();
    capture.command[4] = "dev";
    await write();
    await expect(validateRelease(path, held, names)).rejects.toThrow();
    capture.command[4] = "release";
    receipt.units.pop();
    await write();
    await expect(validateRelease(path, held, names)).rejects.toThrow();
    receipt.units.push(units[5]!);
    receipt.units.push(units[0]!);
    await write();
    await expect(validateRelease(path, held, names)).rejects.toThrow();
    receipt.units.pop();
    await write();
    await writeFile(strings[0]!, "tampered");
    await expect(validateRelease(path, held, names)).rejects.toThrow();
    await expect(validateRelease(path, {...held, status: 1}, names)).rejects.toThrow();
  } finally { await rm(root, {recursive: true, force: true}); }
});
