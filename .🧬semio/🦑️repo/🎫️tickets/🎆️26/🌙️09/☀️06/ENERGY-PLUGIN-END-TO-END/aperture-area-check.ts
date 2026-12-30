import {strict as assert} from "node:assert";
import {join} from "node:path";
import Ajv from "ajv";
import {ShapeUtils, Vector2, Vector3} from "three";

const here = import.meta.dir, decode = await Bun.file(process.argv[2]!).text();
const vector = await Bun.file(join(here, "aperture-area.fixture.json")).json();
const rule = await Bun.file(join(here, "aperture-area.schema.json")).json();
assert.equal(new Ajv({strict: true}).validate(rule, vector), true);
type Point = [number, number, number];
const ring = vector.ring as Point[];
const plus = await Bun.file(join(here, "🗑️generated/energyplus-oracle/runtime/Energy+.schema.epJSON")).json();
const fenestrationRule = Object.values(plus.properties["FenestrationSurface:Detailed"].patternProperties)[0]!;
const row = {surface_type: "Window", construction_name: "Glazing", building_surface_name: "East Wall",
  ...Object.fromEntries(ring.flatMap((p, index) => ["x", "y", "z"].map((axis, j) => [`vertex_${index + 1}_${axis}_coordinate`, p[j]])))};
assert.equal(new Ajv({strict: false}).validate(fenestrationRule, row), true);
const [a, b, c] = ring.map(point => new Vector3(...point));
const oldArea = a!.distanceTo(b!) * b!.distanceTo(c!);
const area = Math.abs(ShapeUtils.area(ring.map(([, y, z]) => new Vector2(y, z))));
assert(decode.includes("distance(corners[0], corners[1]) * distance(corners[1], corners[2])"));
assert(Math.abs(oldArea - vector.priorAdjacentProductM2) < 1e-10);
assert(Math.abs(area - vector.areaM2) < 1e-10);
assert.notEqual(area, oldArea);
console.log({officialSchema: true, polygonAreaM2: area, oldAdjacentProductM2: oldArea});
