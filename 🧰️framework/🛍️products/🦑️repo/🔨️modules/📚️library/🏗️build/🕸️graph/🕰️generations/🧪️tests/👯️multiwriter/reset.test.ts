import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { join } from "node:path";
import { createGenerationStoreV1, GENERATION_POLICY_V1, readGenerationPointerV1 } from "../../🟨️.mjs";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import cases from "./reset.json";

test("reset chooses the current generation inside the writer and preserves an explicit fence", async () => {
  const prior = "a".repeat(64), latest = "b".repeat(64);
  for (const row of cases) {
    const root = await mkdtemp(join(tmpdir(), "generation-reset-"));
    await using cleanup = { [Symbol.asyncDispose]: () => rm(root, {force:true, recursive:true}) };
    const path = join(root, GENERATION_POLICY_V1.pointer);
    const pointer = (generation: number, manifest: string, parent: string | null) =>
      ({version: 1 as const, generation, manifest, parent});
    const old = pointer(0, prior, null), competing = pointer(1, latest, prior);
    await writeFile(path, Buffer.from(JSON.stringify(old)));
    const store = createGenerationStoreV1({
      root, holds: async () => true, resources: {facts: "facts"},
      lease: {async exclusive(resource, body) {
        expect(resource).toBe("facts");
        await writeFile(path, Buffer.from(JSON.stringify(competing)));
        return body();
      }},
    });
    const expected = row.expectedGeneration === null ? undefined : row.expectedGeneration === 0 ? old : competing;
    const published = await store.invalidate({reason: "reset", expected});
    const actual = readGenerationPointerV1(await readFile(path));
    using db = new Database(":memory:");
    db.exec("CREATE TABLE head (generation INTEGER, manifest TEXT, parent TEXT)");
    db.run("INSERT INTO head VALUES (1, ?, ?)", [latest, prior]);
    const fence = row.expectedGeneration;
    const result = db.run("UPDATE head SET generation=generation+1, parent=manifest, manifest=NULL WHERE ? IS NULL OR generation=?", [fence, fence]);
    const head = db.query("SELECT generation, manifest, parent FROM head").get();
    expect(published).toBe(row.published);
    expect(published).toBe(result.changes === 1);
    expect(actual.generation).toBe(row.generation);
    expect(actual.manifest === null).toBe(row.reset);
    expect({generation: actual.generation, manifest: actual.manifest, parent: actual.parent}).toEqual(head);
  }
});
