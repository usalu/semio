import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { dashboardCatalogEnvironmentV1 } from "../🟦️.ts";
import rows from "./catalog.json" with { type: "json" };

for (const row of rows) test(row.name, async () => {
  const root = mkdtempSync(join(tmpdir(), "dashboard-catalog-"));
  const db = new Database(":memory:");
  try {
    const catalog = join(root, "published");
    const provider = { ownerRoot: "app", sourcePath: "app/catalog/🟦️.ts", consumerRoots: ["app"] };
    if (row.registry) writeFileSync(join(root, "📋️build-owners.json"), JSON.stringify({
      version: 1,
      owners: [{ name: "app", root: "app", manifest: "app/📋️project.json", packages: [] }],
      catalogProviders: row.provider ? [provider] : [],
    }));
    const environment = row.configured === null ? { KEEP: "yes" } : { KEEP: "yes", SEMIO_PLUGIN_CATALOG: row.configured };
    let resolved = false;
    const result = await dashboardCatalogEnvironmentV1(root, environment, async workspace => {
      expect(workspace).toBe(root);
      resolved = true;
      return catalog;
    });
    const oracle = db.query("SELECT coalesce(?1, CASE WHEN ?2 AND ?3 THEN ?4 END) AS catalog").get(row.configured, Number(row.registry), Number(row.provider), catalog) as { catalog: string | null };
    expect(result.SEMIO_PLUGIN_CATALOG ?? null).toBe(oracle.catalog);
    expect(resolved).toBe(row.resolved);
    expect(result.KEEP).toBe("yes");
  } finally {
    db.close();
    rmSync(root, { recursive: true, force: true });
  }
});
