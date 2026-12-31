import { expect, test } from "bun:test";
import * as THREE from "three";
import { decodePayload } from "../../../../../🎬️scene/📐️math/🧊️brep/🟦️.ts";
import { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";
import { verifySphereSource } from "./🟦️.ts";
import fixture from "./cases.json";
import sphereWire from "../../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-sphere.json";

const sphere = decodePayload(new TextEncoder().encode(JSON.stringify(sphereWire))).sphere!;
for (const row of fixture) test(row.name, async () => {
  const model = new THREE.Group();
  const geometry = new THREE.SphereGeometry(row.renderRadius ?? 1, 16, 8);
  if (row.open) geometry.setDrawRange(0, geometry.index!.count - 3);
  const object = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial());
  model.add(object);
  model.scale.fromArray(row.scale);
  model.position.fromArray(row.pose);
  model.updateMatrixWorld(true);
  try {
    const source = await new Slices().drain(verifySphereSource({ model, sphere: { band: sphere, frame: object } }));
    expect(Boolean(source)).toBe(row.verified);
    if (source) {
      const analytic = new THREE.Sphere(new THREE.Vector3(...source.center), source.radius);
      expect(analytic.center.toArray()).toEqual([row.pose[0]!, row.pose[1]!, row.pose[2]!]);
      expect(analytic.radius).toBe(Math.abs(row.scale[0]!));
      const position = geometry.getAttribute("position");
      for (let index = 0; index < position.count; index++) {
        const world = new THREE.Vector3().fromBufferAttribute(position, index).applyMatrix4(object.matrixWorld);
        expect(analytic.distanceToPoint(world)).toBeCloseTo(0, 5);
      }
    }
  } finally {
    geometry.dispose();
    object.material.dispose();
  }
});
