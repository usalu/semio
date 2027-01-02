import { afterAll, expect, test } from "bun:test";
import { mkdtempSync, mkdirSync, writeFileSync, renameSync, rmSync, lstatSync, readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { captureCatalogGuardV1, withObservedBrowserSessionV1 } from "./🟦️.ts";
import { withBrowserBuildCatalogV1 } from "../../../🟦️.ts";
import fixture from "./🔣️.json";

const root = mkdtempSync(join(tmpdir(), "catalog-guard-"));
afterAll(() => rmSync(root, { recursive: true, force: true }));
for (const [name, content] of Object.entries(fixture.files)) {
  const file = join(root, name);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, content);
}
test("a changed and restored catalog cannot pass the original observation", () => {
  const guard = captureCatalogGuardV1([root]);
  guard();
  const file = join(root, "plugins/list.ts");
  const db = new Database(":memory:");
  const sample = () => { const stat = lstatSync(file, { bigint: true }); return [String(stat.ino), String(stat.ctimeNs), readFileSync(file, "utf8")] as const; };
  const initial = sample();
  const unchanged = () => { const now = sample(); return (db.query("select ?1 = ?4 and ?2 = ?5 and ?3 = ?6 as same").get(...initial, ...now) as { same: number }).same; };
  writeFileSync(file + ".next", fixture.replacement);
  renameSync(file + ".next", file);
  expect(guard).toThrow();
  expect(unchanged()).toBe(0);
  writeFileSync(file + ".next", fixture.files["plugins/list.ts"]);
  renameSync(file + ".next", file);
  expect(guard).toThrow();
  expect(unchanged()).toBe(0);
  db.close();
});

test("ordinary browser route refuses a changed catalog before publication", async () => {
  let published = false;
  const env: Record<string, string | undefined> = {};
  await expect(withBrowserBuildCatalogV1(env, async () => root, async recheck => {
    const file = join(root, "plugins/list.ts");
    writeFileSync(file + ".next", fixture.replacement);
    renameSync(file + ".next", file);
    await recheck();
    published = true;
  }, async () => {}, async (catalog, body) => {
    const check = captureCatalogGuardV1([catalog]);
    return body(async () => check());
  })).rejects.toThrow("Catalog changed");
  expect(published).toBe(false);
  expect(env.SEMIO_PLUGIN_CATALOG).toBeUndefined();
});

test("a change during session preparation prevents starting the build", async () => {
  let built = false;
  const env: Record<string, string | undefined> = {};
  await expect(withBrowserBuildCatalogV1(env, async () => root, async () => { built = true; }, async () => {
    writeFileSync(join(root, "catalog.json"), "changed");
  }, async (catalog, body) => {
    const check = captureCatalogGuardV1([catalog]);
    return body(async () => check());
  })).rejects.toThrow("Catalog changed");
  expect(built).toBe(false);
  expect(env.SEMIO_PLUGIN_CATALOG).toBeUndefined();
});

test("a session replaced after preparation cannot be published", async () => {
  let published = false;
  await expect(withObservedBrowserSessionV1(root, async () => {}, async () => true, async recheck => {
    const file = join(root, "plugins/list.ts");
    writeFileSync(file + ".next", fixture.replacement);
    renameSync(file + ".next", file);
    await recheck();
    published = true;
  })).rejects.toThrow("Catalog changed");
  expect(published).toBe(false);
  await expect(withObservedBrowserSessionV1(root, async () => {}, async () => false, async () => {})).rejects.toThrow("session");
});

test("an entry config replacement prevents publication", async () => {
  const config = join(root, "config.ts");
  writeFileSync(config, "export default 1");
  let published = false;
  await expect(withObservedBrowserSessionV1([root, config], async () => {}, async () => true, async recheck => {
    writeFileSync(config + ".next", "export default 2");
    renameSync(config + ".next", config);
    await recheck();
    published = true;
  })).rejects.toThrow("Catalog changed");
  expect(published).toBe(false);
});
