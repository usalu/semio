import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { Matrix4, Vector3 } from "three";

const cad = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any";
const configRoot = `${cad}/✏️editor/🎭️modes/✏️edit/🪟️windows/🎚️config`;
const viewportSchema = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔭️scene-schema/🟦️.ts";
const { parseCadWorldWindowConfig } = await import(pathToFileURL(resolve(configRoot, "🧬️schema/🟦️.ts")).href);
const { parseCameraState } = await import(pathToFileURL(resolve(viewportSchema)).href);
const { valid: [config] } = await Bun.file(resolve(configRoot, "🧪️tests/🧫️fixtures/🔬️contract/🪪️document/🔣️.json")).json();
const { constructionPlaneViews: fixture } = await Bun.file(resolve(cad, "🧪️tests/🧫️fixtures/🔭️view-commands/🔣️.json")).json();

const vector = (point: [number, number, number]) => new Vector3(...point);
const cameraDistance = vector(fixture.camera.position).distanceTo(vector(fixture.camera.target));
assert.equal(parseCadWorldWindowConfig(config).camera.up, undefined);
assert.throws(() => parseCadWorldWindowConfig({ ...config, camera: { ...config.camera, up: [3, 7] } }), TypeError);

for (const { id, origin, xAxis, yAxis: up, target, position } of fixture.views) {
  const x = vector(xAxis);
  const y = vector(up);
  const planeFrame = new Matrix4().makeBasis(x, y, x.clone().cross(y)).setPosition(vector(origin));
  const focus = vector(fixture.focus).applyMatrix4(planeFrame.clone().invert());
  const projected = new Vector3(focus.x, focus.y, 0).applyMatrix4(planeFrame);
  const eye = new Vector3(focus.x, focus.y, cameraDistance).applyMatrix4(planeFrame);
  assert(projected.distanceTo(vector(target)) < 1e-9, `${id} focus`);
  assert(eye.distanceTo(vector(position)) < 1e-9, `${id} eye`);

  const record = { position, target, up, zoom: fixture.camera.zoom };
  const saved = parseCadWorldWindowConfig({ ...config, camera: { ...config.camera, ...record, projection: { ...config.camera.projection, kind: "orthographic" } } });
  assert.deepEqual(saved.camera.up, up, `${id} window config up`);
  const projection = { mode: { kind: "orthographic" }, orientation: { type: "free" } };
  const rendered = parseCameraState(JSON.stringify({ ...record, projection, projectionFrame: "preserveCamera" }));
  assert.deepEqual(rendered.up, up, `${id} viewport up`);
  assert.deepEqual(rendered.projectionSpec, projection, `${id} viewport projection`);
  assert.equal(rendered.projection, "orthographic", `${id} projection family`);
  assert.equal(rendered.projectionFrame, "preserveCamera", `${id} framing policy`);
}

console.log(`${fixture.views.length} construction-plane views matched the Three.js oracle and both camera parsers`);
