import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { Database } from "bun:sqlite";

const root = resolve(import.meta.dir, "../../../../../../..");
const require = createRequire(join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/package.json"));
const Ajv = require("ajv");
const [schemaPath, casesPath, snapshotPath] = process.argv.slice(2);
const schema = await Bun.file(schemaPath).json();
const cases = await Bun.file(casesPath).json();
const snapshot = await Bun.file(snapshotPath).json();
const ajv = new Ajv({ strict: false });
ajv.addFormat("double", { type: "number", validate: Number.isFinite });
const validate = ajv.compile(schema.properties.footprintPoint);
const db = new Database(":memory:");
db.exec("create table points(solid text, ring int, vertex int, id text, x real, y real, primary key(solid, ring, vertex), unique(solid, id))");
const insert = db.query("insert into points values (?, ?, ?, ?, ?, ?)");
for (const solid of snapshot.solids) {
  for (const [ring, coordinates] of [solid.outline, ...solid.holes].entries()) {
    for (const [vertex, [x, y]] of coordinates.entries()) {
      insert.run(solid.id, ring, vertex, solid.footprintVertexIds[ring][vertex], x, y);
    }
  }
}
const match = db.query(`
  with extent as (
    select count(distinct ring) as rings, sum(ring = $ring) as vertices
    from points where solid = $solid
  )
  select current.id from extent
    join points current on current.solid = $solid and current.ring = $ring and current.vertex = $vertex
    join points previous on previous.solid = $solid and previous.ring = $ring and previous.vertex = ($vertex + vertices - 1) % vertices
    join points next on next.solid = $solid and next.ring = $ring and next.vertex = ($vertex + 1) % vertices
  where rings = $rings and vertices = $vertices and current.id = $identity
    and previous.x = $px and previous.y = $py and current.x = $x and current.y = $y and next.x = $nx and next.y = $ny
`);
for (const test of cases) {
  const { operation, expected } = test;
  const point = operation.footprintPoint;
  if (!validate(point)) throw Error(test.id + " " + JSON.stringify(validate.errors));
  const active = match.get({
    $solid: operation.id,
    $ring: point.ring,
    $vertex: point.vertex,
    $rings: point.ringCount,
    $vertices: point.vertexCount,
    $identity: point.vertexId,
    $px: point.previous[0],
    $py: point.previous[1],
    $x: point.from[0],
    $y: point.from[1],
    $nx: point.next[0],
    $ny: point.next[1],
  });
  if (Boolean(active) !== (expected !== null)) throw Error(test.id + " disagrees with the stored point");
}
console.log("Ajv and SQLite agreed on " + cases.length + " exact footprint point cases");
