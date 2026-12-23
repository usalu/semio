/** 🕵️ Runs the real drawing pipeline on the metabolism model and reports how the lines under the drawn stubs were classified. */
import { join } from "node:path";
import * as THREE from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { Occluders } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/📐️line-visibility/🟦️.ts";
import { drawIconSvg } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";

const root = join(import.meta.dir, "../../../../../../..");
const bytes = await Bun.file(join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🖼️assets/🌱️metabolism/🏙️metabolism-model/🧊️.glb")).arrayBuffer();
const loaded = await new Promise((resolve, reject) => new GLTFLoader().parse(bytes, "", resolve, reject));
const scene = new THREE.Scene(), frame = new THREE.Group();
frame.rotation.x = Math.PI / 2;
frame.add(loaded.scene);
scene.add(frame);
const sphere = new THREE.Box3().setFromObject(frame).getBoundingSphere(new THREE.Sphere());
const camera = new THREE.OrthographicCamera(-600, 600, 450, -450, 0.1, 10_000);
camera.up.set(0, 1, 0);
camera.position.copy(sphere.center).addScaledVector(new THREE.Vector3(30, 25, 40).normalize(), Math.max(Math.hypot(30, 25, 40), sphere.radius + 0.1));
camera.lookAt(sphere.center);
camera.zoom = 450 / (sphere.radius * 1.02);
camera.updateProjectionMatrix();
const stubs = [[[643.25, 356.4], [643.25, 397.5]], [[629.2, 345.25], [655.9, 329.3]], [[833, 507.9], [852.3, 570]]];
const calls = [];
const classify = Occluders.prototype.classify;
Occluders.prototype.classify = function* (segment) {
  const spans = yield* classify.call(this, segment);
  calls.push({ segment, spans });
  return spans;
};
const svg = await drawIconSvg(scene, camera, { assetUrl: "metabolism.glb", format: "svg", width: 1200, height: 900, background: "#ffffff", camera: { position: [30, 25, 40], target: [0, 0, 0], zoom: 1 }, lights: { ambientIntensity: 0.5, ambientColor: "#ffffff", sunAzimuth: 30, sunElevation: 45, sunIntensity: 0.8, sunColor: "#ffffff" }, drawing: { visibleColor: "#111111", outlineLines: true } }, { stroke: "#111111" });
const drawn = [];
for (const [, data] of svg.slice(svg.indexOf('id="visible-lines"')).matchAll(/ d="([^"]*)"/g)) {
  for (const chain of data.match(/M[^M]*/g)) {
    const values = chain.match(/-?\d*\.?\d+/g).map(Number);
    for (let at = 0; at + 3 < values.length; at += 2) drawn.push([[values[at] + 600, values[at + 1] + 450], [values[at + 2] + 600, values[at + 3] + 450]]);
  }
}
console.log("== classified", calls.length, "drawn segments", drawn.length);
for (const [from, to] of stubs) {
  const u = [to[0] - from[0], to[1] - from[1]], length = Math.hypot(...u);
  console.log("== stub", from.join(), to.join(), "drawn", JSON.stringify(drawn.filter((pair) => pair.some((point) => Math.hypot(point[0] - from[0], point[1] - from[1]) < 3 || Math.hypot(point[0] - to[0], point[1] - to[1]) < 3))));
  for (const { segment, spans } of calls) {
    const [a, b] = segment.map((point) => [point[0] + 600, point[1] + 450, point[2]]);
    const off = (p) => Math.abs((p[0] - from[0]) * u[1] - (p[1] - from[1]) * u[0]) / length;
    const along = (p) => ((p[0] - from[0]) * u[0] + (p[1] - from[1]) * u[1]) / length;
    if (off(a) > 2 || off(b) > 2 || Math.max(along(a), along(b)) < 1 || Math.min(along(a), along(b)) > length - 1) continue;
    console.log("  ", a.map((v) => +v.toFixed(5)).join(), "->", b.map((v) => +v.toFixed(5)).join(), JSON.stringify(spans.map((s) => [+s.range[0].toFixed(3), +s.range[1].toFixed(3), s.hidden ? "h" : "v"])));
  }
}
