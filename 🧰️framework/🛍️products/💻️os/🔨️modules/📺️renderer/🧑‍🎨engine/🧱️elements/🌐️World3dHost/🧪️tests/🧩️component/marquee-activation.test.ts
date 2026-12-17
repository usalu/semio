import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import cases from "../🧫️fixtures/marquee-activation.json";
import { world3dMarqueePathActive } from "../../🎯️marquee-and-bridges/🟦️.tsx";

const database = new Database(":memory:");
const vote = database.query(`
  WITH points AS (
    SELECT key AS ordinal, json_extract(value, '$[0]') AS x, json_extract(value, '$[1]') AS y
    FROM json_each(?1)
  )
  SELECT EXISTS(
    SELECT 1 FROM points AS point, points AS origin
    WHERE origin.ordinal = 0 AND point.ordinal > 0
      AND (?2 = 'lasso' OR point.ordinal = (SELECT max(ordinal) FROM points))
      AND (point.x-origin.x)*(point.x-origin.x) + (point.y-origin.y)*(point.y-origin.y) > 16
  ) AS active
`);

for (const fixture of cases) test(fixture.name, () => {
  const oracle = vote.get(JSON.stringify(fixture.path), fixture.method) as { active: number };
  expect(Boolean(oracle.active)).toBe(fixture.active);
  expect(world3dMarqueePathActive(fixture.method as "rectangle" | "lasso", fixture.path.map(([x, y]) => ({ x, y })))).toBe(fixture.active);
});
