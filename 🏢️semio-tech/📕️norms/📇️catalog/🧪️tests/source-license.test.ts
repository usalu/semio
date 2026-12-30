import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, posix } from "node:path";
import { captureCheckoutSnapshotV1 } from "../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { normsCatalogPublicationV1 } from "../🟦️.ts";
import { normsComponentManifestPathsV1, withNormsReleaseSourceV1 } from "../📸️source/🟦️.ts";
import fixture from "./source-license.json" with { type: "json" };

test("the retained Norms release requires the repository license inside its source cut", async () => {
  const output = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!output) throw Error("Ticket output required");
  const base = realpathSync(mkdtempSync(join(output, "n-")));
  const workspace = join(base, "live"), previous = process.env.SEMIO_LAND_CACHE;
  process.env.SEMIO_LAND_CACHE = base;
  try {
    using db = new Database(":memory:");
    const oracle = db.query("select exists(select 1 from json_each(?1) where value = 'LICENSE.md') as accepted");
    const declaration = posix.join(normsCatalogPublicationV1().ownerRoot, "🔣️.json");
    for (const path of ["LICENSE.md", declaration, ...normsComponentManifestPathsV1()]) {
      const target = join(workspace, path);
      mkdirSync(dirname(target), { recursive: true });
      writeFileSync(target, await Bun.file(join(import.meta.dir, "../../../..", path)).bytes());
    }
    for (const row of fixture) {
      const expected = oracle.get(JSON.stringify(row.entries)) as { accepted: number };
      expect(Boolean(expected.accepted)).toBe(row.accepted);
      const cut = await captureCheckoutSnapshotV1({ workspace, entries: row.entries, settle: false });
      const release = withNormsReleaseSourceV1(workspace, cut.digest, new AbortController().signal, async source => source.components.length);
      if (row.accepted) expect(await release).toBe(normsComponentManifestPathsV1().length);
      else await expect(release).rejects.toThrow();
    }
  } finally {
    if (previous === undefined) delete process.env.SEMIO_LAND_CACHE; else process.env.SEMIO_LAND_CACHE = previous;
    rmSync(base, { recursive: true, force: true });
  }
});
