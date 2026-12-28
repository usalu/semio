import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { Ray, Vector3 } from "three";

const [displaced, nearest, preview] = await Promise.all(["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🔁️document-replacement/🧪️tests/displaced-writer.json","🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🔭️unit-2/🧫️fixtures/🎯️nearest-mesh/🔣️.json","🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧬️component-preview/🧭️selection-owner/mesh-preview-pages.json"].map(path => Bun.file(path).json()));

test("SQLite independently selects foreign writes still eligible to be displaced", () => {
  using db = new Database(":memory:");
  const selection = db.query(`
    SELECT
      json_extract(value, '$.name') AS name,
      coalesce(json_extract(value, '$.issuer') != json_extract(value, '$.id'), 1)
        AND json_extract(value, '$.writes')
        AND NOT json_extract(value, '$.terminal')
        AND NOT json_extract(value, '$.committed')
        AND NOT json_extract(value, '$.handedOff') AS selected
    FROM json_each(?)
  `).all(JSON.stringify(displaced));
  expect(selection).toEqual(displaced.map((row: { name: string; selected: boolean }) => ({
    name: row.name,
    selected: Number(row.selected),
  })));
});

test("Three.js independently resolves the nearest visible triangle from the center ray", () => {
  const origin = new Vector3().fromArray(nearest.camera);
  const ray = new Ray(origin, new Vector3().sub(origin).normalize());
  for (const row of nearest.cases) {
    const hits = row.objects.flatMap(({ id, z }: { id: string; z: number }) => {
      const corners = [0, 3, 6].map(offset => new Vector3().fromArray(nearest.triangle, offset).add(new Vector3(0, 0, z)));
      const hit = ray.intersectTriangle(corners[0]!, corners[1]!, corners[2]!, true, new Vector3());
      return hit ? [{ id, distance: hit.distanceTo(origin) }] : [];
    }).sort((a: { distance: number }, b: { distance: number }) => a.distance - b.distance);
    expect(hits[0] ?? null).toEqual(row.expected);
  }
});

test("SQLite independently verifies the preview page boundaries and progress fractions", () => {
  using db = new Database(":memory:");
  for (const row of preview.cases) {
    const pages = db.query(`
      WITH RECURSIVE ranges(start) AS (
        SELECT 0 WHERE ?1 > 0 UNION ALL SELECT start + ?2 FROM ranges WHERE start + ?2 < ?1
      )
      SELECT min(?2, ?1 - start) AS size FROM ranges
    `).all(row.count, preview.capacity);
    expect(pages).toEqual(row.pages.map((size: number) => ({ size })));
  }
  for (const row of preview.progress) {
    const result = db.query("SELECT coalesce(min(1.0, cast(?1 AS real) / nullif(?2, 0)), 0.0) AS fraction")
      .get(row.completed, row.total);
    expect(result).toEqual({ fraction: row.fraction });
  }
});

test("SQLite independently checks framework discovery for known plugin owners", async () => {
  using db = new Database(":memory:");
  const cases: { arguments: { query: string; owner?: string }; names: string | null }[] = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🔬️quick/🧫️fixtures/framework-actions.json").json();
  const source = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🧱️source-builders/🦀️.rs").text();
  const plugins = [...source.matchAll(/pub fn (?:note|cad)_descriptor\(\)[\s\S]*?plugin_id: "([^"]+)"/g)]
    .map(match => match[1]);
  expect(plugins.sort()).toEqual(["cad", "note"]);
  const search = db.query(`
    SELECT CASE WHEN count(*) = 1 AND ?2 = 'undo' THEN 'framework.undo' END AS names
    FROM json_each(?1) WHERE value = ?3
  `);
  for (const row of cases) {
    expect(search.get(JSON.stringify(plugins), row.arguments.query, row.arguments.owner ?? null)).toEqual({ names: row.names });
  }
});
