import {strict as assert} from "node:assert";
import {join} from "node:path";
import Ajv from "ajv";
import {Box3, Vector3} from "three";

const here = import.meta.dir;
const fixture = await Bun.file(join(here, "overhang-parity.fixture.json")).json();
const schema = await Bun.file(join(here, "overhang-parity.schema.json")).json();
assert.equal(new Ajv({strict: true}).validate(schema, fixture), true);
const eplus = await Bun.file(join(here, "🗑️generated/energyplus-oracle/runtime/Energy+.schema.epJSON")).json();
const entry = Object.values(eplus.properties["Shading:Overhang:Projection"].patternProperties)[0]!;
const valid = new Ajv({strict: false}).compile(entry);
const [encoder, decoder, mutation, simulation] = await Promise.all(process.argv.slice(2).map(p => Bun.file(p).text()));
assert.ok(encoder.includes("window.overhang_depth_m / if window.height_m > 0.0"));
assert.ok(decoder.includes('number_or(shade, "depth_as_fraction_of_window_door_height", 0.0) * height'));
assert.ok(!decoder.includes('"left_extension_from_window_door_width"'));
assert.ok(mutation.includes("vertices_m: Some(payload.new_vertices_m.clone())"));
assert.ok(!mutation.includes("height_m: Some"));
assert.ok(simulation.includes("fenestration.overhang_offset_m.max(0.0)"));

const aperture = new Box3().setFromPoints(fixture.window.vertices.map((point: [number, number, number]) => new Vector3(...point))).getSize(new Vector3());
const {depth, authoredHeight} = fixture.window;
const storedRatio = depth / authoredHeight;
const exactRatio = depth / aperture.z;
assert.equal(aperture.z, 3);
assert.equal(storedRatio * aperture.z, 1.5);
assert.equal(exactRatio * aperture.z, 1);
console.log("Edited aperture:", {geometryHeight: aperture.z, authoredHeight, externalDepthWithCurrentExport: storedRatio * aperture.z, exactDepth: depth});
for (const row of fixture.cases) {
  const {left, right, tilt, offset} = row.external;
  assert.equal(valid({window_or_door_name: "Window", height_above_window_or_door: offset, tilt_angle_from_window_door: tilt, left_extension_from_window_door_width: left, right_extension_from_window_door_width: right, depth_as_fraction_of_window_door_height: exactRatio}), true, row.name);
  const externalDirection = new Vector3(0, -1, 0).applyAxisAngle(new Vector3(1, 0, 0), (tilt - 90) * Math.PI / 180);
  const nativeDirection = new Vector3(0, -1, 0);
  const externalWidth = aperture.x + left + right;
  const externalDepth = externalDirection.length() * depth;
  assert.ok(Math.abs(externalWidth - row.result.width) < 1e-10);
  assert.ok(Math.abs(externalDepth - row.result.depth) < 1e-10);
  const matchesNative = Math.abs(externalWidth - aperture.x) < 1e-10 && externalDirection.distanceTo(nativeDirection) < 1e-10 && offset === Math.max(0, offset);
  assert.equal(matchesNative, row.supported, row.name);
}
console.log("Four official-schema-valid overhang vectors independently evaluated against native geometry");
