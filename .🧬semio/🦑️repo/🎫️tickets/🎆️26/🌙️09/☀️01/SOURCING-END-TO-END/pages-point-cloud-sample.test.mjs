import assert from "node:assert/strict";
import test from "node:test";
import { PLYLoader } from "three/addons/loaders/PLYLoader.js";
import { PNG } from "pngjs";
import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";
import { Quaternion, Vector3 } from "three";
import { placementProjected, placementRaster } from "./pages-placement.mjs";
import { pointCloudPlacementFixture } from "./pages-point-cloud-sample.mjs";

test("the Pages point placement sample is an independently decoded nondegenerate cyan cloud", () => {
  const fixture = pointCloudPlacementFixture();
  const geometry = new PLYLoader().parse(Uint8Array.from(fixture.bytes).buffer);
  try {
    assert.equal(fixture.mediaType, "application/vnd.ply");
    assert.equal(geometry.getAttribute("position").count, fixture.pointCount);
    assert.ok(fixture.pointCount > 300);
    assert.deepEqual(Array.from(geometry.getAttribute("color").array.slice(0, 3)), [0, 1, 1]);
    geometry.computeBoundingBox();
    assert.ok(geometry.boundingBox.max.x > geometry.boundingBox.min.x);
    assert.ok(geometry.boundingBox.max.z > geometry.boundingBox.min.z);
  } finally { geometry.dispose(); }
});

test("point placement paint evidence counts cyan pixels but excludes the earlier magenta mesh", () => {
  const canvas = new PNG({ width: 4, height: 1 });
  canvas.data.set([0, 255, 255, 255, 255, 0, 255, 255, 100, 100, 100, 255, 0, 255, 255, 0]);
  const encoded = PNG.sync.write(canvas);
  const points = placementRaster(encoded, true);
  const mesh = placementRaster(encoded);
  assert.equal(points.count, 1);
  assert.equal(mesh.count, 1);
  assert.notEqual(points.digest, mesh.digest);
});

test("the browser verifier matches the distinct stable PLY and GLB projection shapes", () => {
  const cases = JSON.parse(readFileSync(new URL("./pages-placement-shapes.json", import.meta.url), "utf8"));
  const [x, y, z, w] = new Quaternion().setFromAxisAngle(new Vector3(1, 0, 0), cases.placement.rx * Math.PI / 180).toArray();
  const host = new JSDOM('<div class="semio-world-3d-host" data-surface-id="mine"></div>');
  const previous = globalThis.document;
  try {
    globalThis.document = host.window.document;
    const element = globalThis.document.querySelector("div");
    for (const row of cases.rows) {
      const pose = { position: [cases.placement.x, 0, 0], rotation: [x, y, z, w], scale: row.scale };
      element.setAttribute("data-points-json", JSON.stringify([{ ...pose, url: "blob:fixture", format: "ply" }]));
      element.setAttribute("data-meshes-json", JSON.stringify([{ id: "mesh", url: "blob:fixture" }]));
      element.setAttribute("data-instances-json", JSON.stringify([{ ...pose, meshId: "mesh" }]));
      assert.equal(placementProjected({ surface: "mine", uri: "blob:fixture", placement: cases.placement, pointCloud: row.pointCloud }), row.matches,
        JSON.stringify(row));
    }
  } finally { globalThis.document = previous; host.window.close(); }
});
