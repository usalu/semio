import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Vector3 } from "three";
import schema from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🎬️scene/🧪️tests/🧫️fixtures/window-bays.schema.json";
import fixture from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🎬️scene/🧪️tests/🧫️fixtures/window-bays.json";

test("the scene window fixture matches independent projected geometry and deterministic bay order", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const scene = fixture.windows.flatMap(window => {
    const host = fixture.surfaces.find(row => row.id === window.host);
    if (!host || host.ring.length < 3) return [];
    const vertices = host.ring.map(point => new Vector3(...point as [number, number, number]));
    const normal = new Vector3().crossVectors(vertices[1]!.clone().sub(vertices[0]!), vertices[2]!.clone().sub(vertices[0]!)).normalize();
    const along = new Vector3().crossVectors(new Vector3(0, 0, 1), normal).normalize();
    const up = new Vector3().crossVectors(normal, along);
    const siblings = fixture.windows.filter(row => row.host === window.host);
    const rank = siblings.findLastIndex(row => row.id === window.id);
    const horizontal = vertices.map(point => point.dot(along));
    const span = (Math.max(...horizontal) - Math.min(...horizontal)) / siblings.length;
    const center = Math.min(...horizontal) + (rank + 0.5) * span;
    const halfWidth = window.area / (window.height * 2);
    const base = Math.min(...vertices.map(point => point.dot(up))) + window.sill;
    const planeOffset = vertices[0]!.dot(normal);
    const corners = window.ring.length ? window.ring.map(point => new Vector3(...point as [number, number, number])) : [
      [center - halfWidth, base], [center + halfWidth, base],
      [center + halfWidth, base + window.height], [center - halfWidth, base + window.height],
    ].map(([x, y]) => new Vector3().addScaledVector(along, x!).addScaledVector(up, y!).addScaledVector(normal, planeOffset));
    return [{ id: window.id, ring: corners.map(point => point.addScaledVector(normal, fixture.lift).toArray()) }];
  });
  expect(scene.map(row => row.id)).toEqual(fixture.rendered.map(row => row.id));
  for (const [at, actual] of scene.entries()) {
    const expected = fixture.rendered[at]!.ring;
    expect(actual.ring).toHaveLength(expected.length);
    for (const [index, corner] of actual.ring.entries()) {
      expect(new Vector3(...corner).distanceTo(new Vector3(...expected[index]! as [number, number, number]))).toBeLessThan(1e-10);
    }
  }
  expect(fixture.dense.windowReads).toBe(2 * fixture.dense.windows);
  expect(fixture.dense.wallSpan / fixture.dense.windows).toBe(2);
});
