import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { retainedCatalogRootFromDataV1 } from "../../../../../🎛️commands/🛠️dev/🎮️playground/🗂️catalog/🟦️.ts";
import fixture from "../../../../../../🎛️dashboard/🧱️invocation-catalog/🧪️tests/🔬️unit/workspace-playgrounds.json" with { type: "json" };

test("the dashboard and playground tools select the same authored owner projection", () => {
  const provider = fixture.providers[0]!;
  const makePorts = (outputRoot: string) => {
    const publication = JSON.stringify({ ...fixture.publication, outputRoot });
    const files = new Map([
      [provider.sourcePath, ""],
      [provider.sourcePath.replace("🟦️.ts", "🔣️.json"), publication],
      [outputRoot + "/📣️publication.json", publication],
    ]);
    return {
      kind: (path: string) => files.has(path) ? "file" : path === provider.ownerRoot ? "directory" : null,
      readText: (path: string) => files.get(path)!,
    };
  };
  const db = new Database(":memory:");
  try {
    const withinOwner = db.query("SELECT CASE WHEN substr(?1, 1, length(?2) + 1) = ?2 || '/' THEN ?1 ELSE NULL END AS path");
    for (const candidate of [fixture.publication.outputRoot, fixture.foreignOutput]) {
      const expected = withinOwner.get(candidate, fixture.publication.ownerRoot) as { path: string | null };
      if (expected.path === null) expect(() => retainedCatalogRootFromDataV1(fixture.providers, makePorts(candidate))).toThrow();
      else expect(retainedCatalogRootFromDataV1(fixture.providers, makePorts(candidate))).toBe(expected.path);
    }
  } finally { db.close(); }
});
