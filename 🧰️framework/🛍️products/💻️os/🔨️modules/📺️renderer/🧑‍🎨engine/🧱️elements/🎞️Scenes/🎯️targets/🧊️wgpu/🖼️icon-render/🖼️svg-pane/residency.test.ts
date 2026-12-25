import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./residency.json";
import schema from "./residency.schema.json";

test("the SVG preview waits for its committed texture and the packet keeps upload-only keys", async () => {
  const valid = new Ajv().compile(schema);
  expect(valid(fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    const oracle = db.query(`
      WITH RECURSIVE replay(i, state, misses) AS (
        SELECT -1, 'rendering', 0
        UNION ALL
        SELECT replay.i + 1,
          CASE
            WHEN json_extract(?1, '$[' || (replay.i + 1) || ']') = 'exact' THEN 'ready'
            WHEN replay.state = 'ready' OR replay.misses + 1 >= ?2 THEN 'retry'
            ELSE 'rendering'
          END,
          replay.misses + 1
        FROM replay
        WHERE replay.i + 1 < json_array_length(?1)
      )
      SELECT state FROM replay WHERE i >= 0 ORDER BY i`);
    for (const row of fixture.cases) {
      expect<unknown[]>((oracle.all(JSON.stringify(row.observations), fixture.absenceLimit) as { state: unknown }[]).map(({ state }) => state)).toEqual(row.outcomes);
    }
  } finally {
    db.close();
  }

  const pane = await Bun.file(new URL("./🦀️.rs", import.meta.url)).text();
  const packet = await Bun.file("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/🧾️render-commands-and-packet/🦀️.rs").text();
  expect(pane).toContain(`const RESIDENCY_OBSERVATION_LIMIT: u8 = ${fixture.absenceLimit};`);
  expect(pane).toContain(`const RESIDENCY_RETRY_LIMIT: u8 = ${fixture.maxRetries};`);
  expect(pane).toContain("Ok(()) => Work::AwaitingResidency { misses: 0, size: (image.width, image.height) }");
  expect(pane).toContain("Some(Work::Resident) if !self.retiring => stale.map_or(Paint::Rendering(None), Paint::Ready)");
  expect(pane).toMatch(/if resident\(&request\.raster_key\)\s*\{\s*pane\.shown = Some\(Shown \{ key: request\.raster_key\.clone\(\), width: size\.0, height: size\.1 \}\);\s*pane\.work = Some\(Work::Resident\)/u);
  expect(packet).toContain("self.uploads.get(cursor.upload)");
  expect(packet).toMatch(/PreparedRenderUpload::RasterPages \{ key, \.\. \} \| PreparedRenderUpload::SceneRaster \{ key, \.\. \} => PreparedRasterKeepStepV1::Key\(key\)/u);
});
