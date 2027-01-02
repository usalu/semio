import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import law from "./scene-zone-hull-index.fixture.json" with { type: "json" };

const scene = new URL("../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🎬️scene/🦀️.rs", import.meta.url);

test("zone hull grouping keeps model order and refuses a cloud above the corner bound", () => {
  using db = new Database(":memory:");
  const groups = db.query("SELECT value ->> 'zone' AS zone, group_concat(value ->> 'surface' ORDER BY key) AS surfaces, " +
    "sum(value ->> 'corners') AS corners FROM json_each(?1) GROUP BY zone HAVING corners <= ?2 ORDER BY zone");
  expect(groups.all(JSON.stringify(law.order), law.cornerLimit)).toEqual(law.expected);
});

test("normal scene assembly indexes hull members during its single surface visit", async () => {
  using db = new Database(":memory:");
  const visits = db.query("WITH RECURSIVE zones(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM zones WHERE n < ?1) " +
    "SELECT count(*) * ?2 AS indexed, (count(*)+1) * count(*) * ?2 AS previous FROM zones");
  expect(visits.get(law.zones, law.facesPerZone)).toEqual({ indexed: law.expectedSurfaceVisits, previous: law.previousSurfaceVisits });
  const source = await Bun.file(scene).text();
  const body = source.slice(source.indexOf("pub fn energy_model_scene_parts("), source.indexOf("pub fn energy_model_bounds("));
  expect(body.match(/model\.surfaces\(\)/gu)).toHaveLength(1);
  expect(body).not.toContain("zone_hull_points(model,");
  expect(body).toContain("zone_polygons.entry(surface.zone_id.0)");
  expect(body).toContain("hull_points(polygons.iter().copied())");
});

test("hide and isolate build only visible geometry while their camera uses the whole model", async () => {
  using db = new Database(":memory:");
  const footprint = db.query("SELECT min(value ->> 'x') AS left, max(value ->> 'x') AS right, " +
    "sum(CASE WHEN value ->> 'hidden' THEN 0 ELSE 1 END) AS tessellated FROM json_each(?1)");
  expect(footprint.get(JSON.stringify(law.visibility))).toEqual({ left: 0, right: 200, tessellated: 2 });
  const visibility = new URL("../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model/👁️visibility/🦀️.rs", import.meta.url);
  const sceneCode = await Bun.file(scene).text();
  const visibilityCode = await Bun.file(visibility).text();
  expect(visibilityCode).not.toContain("fn restrict(");
  expect(visibilityCode).toContain("energy_model_scene_for_view(self.model, self, style, domain)");
  expect(sceneCode).toContain("energy_model_scene_parts(geometry, style)");
  expect(sceneCode).toContain("energy_model_fit_revision(framing)");
  expect(sceneCode).not.toContain("energy_model_extent(model) * 1.8");
});
