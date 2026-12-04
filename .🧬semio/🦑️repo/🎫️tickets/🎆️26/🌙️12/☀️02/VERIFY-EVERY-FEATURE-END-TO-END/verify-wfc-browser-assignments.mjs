import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { document as corridorDocument } from "../../../../../../../✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🚪️two-room-corridor/🟦️.ts";

const root = new URL("../../../../../../../", import.meta.url);
const [replay2d, replay3d] = process.argv.slice(2);
assert.match(replay2d ?? "", /^wfc-[a-z0-9-]+-(?:wfc)?2d-solve(?:-[0-9]+)?$/u);
assert.match(replay3d ?? "", /^wfc-[a-z0-9-]+-(?:wfc)?3d-solve(?:-[0-9]+)?$/u);
const evidence = (replay, locale) => Bun.file(new URL("./🗑️generated/" + replay + "/" + locale + ".json", import.meta.url)).json();
const expected = await Bun.file(new URL("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🚪️two-room-corridor/🧪️tests/🧫️fixtures/🧩️example/🔣️.json", root)).json();
const sql = new Database(":memory:");
try {
  const compare = sql.query(`
    SELECT (SELECT count(*) FROM json_each($received)) AS slots,
      (SELECT count(*) FROM (
        SELECT key, value FROM json_each($received)
        EXCEPT
        SELECT key, value FROM json_each($expected)
      )) AS unexpected
  `);
  for (const locale of ["en-US", "de-DE"]) {
    const outcome = await evidence(replay3d, locale);
    assert.deepEqual(outcome.errors, []);
    assert.deepEqual(compare.get({ $received: JSON.stringify(outcome.observations.assignments), $expected: JSON.stringify(expected.assignments) }), {
      slots: expected.slots, unexpected: 0,
    });
  }
  const corridor = corridorDocument();
  const colors = Object.fromEntries(corridor.tiles.map(tile => {
    const { r, g, b, a } = tile.media.Vector.paths[0].fill;
    return [tile.id, [r, g, b, a]];
  }));
  const painted = sql.query(`
    WITH solved AS (
      SELECT value->>'id' AS slot, value->>'tile' AS tile, value->'rgba' AS rgba
      FROM json_each($received)
    ),
    edge AS (
      SELECT value->>'fromSlotId' AS source, value->>'toSlotId' AS target
      FROM json_each($edges)
    )
    SELECT (SELECT count(DISTINCT slot) FROM solved) AS slots,
      (SELECT count(*) FROM solved s
        JOIN json_each($colors) c ON c.key=s.tile AND c.value=s.rgba) AS painted,
      (SELECT count(*) FROM edge e
        JOIN solved source_slot ON source_slot.slot=e.source
        JOIN solved target_slot ON target_slot.slot=e.target
        JOIN json_each($rules) r ON r.value->>'allowed'=1 AND (
          (r.value->>'tileAId'=source_slot.tile AND r.value->>'tileBId'=target_slot.tile) OR
          (r.value->>'tileBId'=source_slot.tile AND r.value->>'tileAId'=target_slot.tile)
        )
      ) AS legalEdges
  `);
  for (const locale of ["en-US", "de-DE"]) {
    const outcome = await evidence(replay2d, locale);
    assert.deepEqual(outcome.errors, []);
    assert.deepEqual(painted.get({
      $received: JSON.stringify(outcome.observations.canvas.slots), $colors: JSON.stringify(colors),
      $edges: JSON.stringify(corridor.edges), $rules: JSON.stringify(corridor.rules),
    }), { slots: corridor.slots.length, painted: corridor.slots.length, legalEdges: corridor.edges.length });
  }
  const fixture = await Bun.file(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧫️fixtures/⏯️tool-run/🔣️.json", root)).json();
  const projection = sql.query(`
    SELECT json_extract($fixture, '$.readOnlyRun.units') AS completed,
      json_extract($fixture, '$.readOnlyRun.units') AS total
  `).get({ $fixture: JSON.stringify(fixture) });
  assert.deepEqual(projection, fixture.readOnlyRun.finalPanelProgress);
  console.log("Hosted WFC 2D colors, WFC 2D and 3D assignments, and neutral tool-run completion values match SQLite.");
} finally {
  sql.close();
}
