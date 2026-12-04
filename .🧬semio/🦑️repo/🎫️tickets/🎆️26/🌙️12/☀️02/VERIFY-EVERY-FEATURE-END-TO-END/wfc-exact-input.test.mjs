import { createHash } from "node:crypto";
import { mkdtemp } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import fixture from "./wfc-exact-input-fixture.json";
import { readVerifiedComponentInput, verifyExactComponentInput } from "./exact-component-input.mjs";

test("exact WFC input pairs bind the emitted Pack and JSON to the selected component", () => {
  const hashes = Object.fromEntries(["component", "pack", "json"].map(field =>
    [field, createHash("sha256").update(fixture[field]).digest("hex")]));
  const database = new Database(":memory:");
  try {
    const oracle = database.query("SELECT CASE WHEN ?1 = ?2 AND ?3 = ?4 AND ?5 = ?6 THEN 1 ELSE 0 END AS accepted");
    for (const { field, error } of fixture.cases) {
      const actual = { ...hashes };
      if (field) actual[field] = "0".repeat(64);
      expect(oracle.get(hashes.component, actual.component, hashes.pack, actual.pack, hashes.json, actual.json))
        .toEqual({ accepted: Number(error === null) });
      if (error === null) expect(() => verifyExactComponentInput(hashes, actual)).not.toThrow();
      else expect(() => verifyExactComponentInput(hashes, actual)).toThrow(error);
    }
  } finally {
    database.close();
  }
});

test("the verified reader returns the exact emitted bytes and refuses changed files", async () => {
  const directory = await mkdtemp(fileURLToPath(new URL("./🗑️generated/component-input-", import.meta.url)));
  const paths = {
    component: join(directory, "component.wasm"),
    pack: join(directory, "🛂️.descriptor.semio"),
    json: join(directory, "🔣️.json"),
  };
  const identity = Object.fromEntries(Object.keys(paths).map(field =>
    [field, createHash("sha256").update(fixture[field]).digest("hex")]));
  await Promise.all(Object.entries(paths).map(([field, path]) => Bun.write(path, fixture[field])));
  await Bun.write(join(directory, "component-input.json"), JSON.stringify(identity));
  const read = () => readVerifiedComponentInput(paths.component, directory);
  const emitted = await read();
  expect(emitted.identity).toEqual(identity);
  expect(new TextDecoder().decode(emitted.pack)).toBe(fixture.pack);
  expect(new TextDecoder().decode(emitted.json)).toBe(fixture.json);
  for (const { field, error } of fixture.cases.filter(row => row.field !== null)) {
    await Bun.write(paths[field], fixture[field] + " changed");
    await expect(read()).rejects.toThrow(error);
    await Bun.write(paths[field], fixture[field]);
  }
});
