import assert from "node:assert/strict";
import { test } from "node:test";
import { Vector3 } from "three";
import { viewportCameraStayedV1 } from "./camera-stability.mjs";
import fixture from "./fixtures/camera-stability-cases.json" with {type:"json"};

const {pose} = fixture;
const vector = values => new Vector3().fromArray(values);
for (const row of fixture.cases) {
  test(row.name, () => {
    const samples = row.samples.map(sample => sample && {...pose, ...sample});
    const independent = samples.length > 0 && samples.every(sample => sample !== null &&
      sample.projection === pose.projection &&
      vector(sample.position).equals(vector(pose.position)) &&
      vector(sample.target).equals(vector(pose.target)) &&
      vector(sample.up ?? [0, 0, 1]).equals(vector(pose.up)) &&
      sample.fov === pose.fov && sample.zoom === pose.zoom);
    assert.equal(independent, row.stable);
    assert.equal(viewportCameraStayedV1(pose, samples), independent);
  });
}
