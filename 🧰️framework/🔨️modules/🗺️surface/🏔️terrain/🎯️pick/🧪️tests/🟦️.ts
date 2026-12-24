import { expect, test } from "bun:test";
import Ajv from "ajv/dist/2020";
import { BufferAttribute, BufferGeometry, DoubleSide, Mesh, MeshBasicMaterial, Raycaster, Vector3 } from "three";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const METRES_PER_DEGREE = 111_320;

test("pinned picks match three's raycaster on the same triangles", () => {
  const [originLon, originLat] = fixture.origin as [number, number];
  const east = METRES_PER_DEGREE * Math.cos((originLat * Math.PI) / 180);
  for (const { name, source, rays } of fixture.cases) {
    const [west, south, eastBound, north] = source.bounds as [number, number, number, number];
    const height = source.rowsMillimetres.length;
    const width = source.rowsMillimetres[0]!.length;
    const mask = source.missingSamples;
    const missing = (ordinal: number) => mask !== null && (parseInt(mask.slice(2 * (ordinal >> 3), 2 * (ordinal >> 3) + 2), 16) & (1 << (ordinal & 7))) !== 0;
    const positions = new Float32Array(width * height * 3);
    const indices: number[] = [];
    for (let row = 0; row < height; row++) {
      for (let column = 0; column < width; column++) {
        const lon = west + (eastBound - west) * (column / (width - 1));
        const lat = north + (south - north) * (row / (height - 1));
        const metres = source.rowsMillimetres[height - 1 - row]![column]! / 1000;
        positions.set([(lon - originLon) * east, (lat - originLat) * METRES_PER_DEGREE, metres * fixture.exaggeration], (row * width + column) * 3);
      }
    }
    const present = (vertex: number) => !missing((height - 1 - Math.floor(vertex / width)) * width + (vertex % width));
    for (let row = 0; row < height - 1; row++) {
      for (let column = 0; column < width - 1; column++) {
        const i = row * width + column;
        for (const face of [[i, i + width, i + 1], [i + 1, i + width, i + width + 1]]) if (face.every(present)) indices.push(...face);
      }
    }
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new BufferAttribute(positions, 3));
    geometry.setIndex(indices);
    const mesh = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
    let compared = 0;
    for (const { origin, direction, hit } of rays) {
      const unit = new Vector3(...(direction as [number, number, number])).normalize();
      const found = new Raycaster(new Vector3(...(origin as [number, number, number])), unit).intersectObject(mesh)[0];
      const onVertex = direction[0] === 0 && direction[1] === 0 && found === undefined;
      if (onVertex) continue;
      expect(found !== undefined, `${name} ${JSON.stringify(origin)}`).toBe(hit !== null);
      if (!found || !hit) continue;
      compared++;
      expect(found.point.distanceTo(new Vector3(...(hit.position as [number, number, number])))).toBeLessThan(0.05);
    }
    expect(compared).toBeGreaterThan(20);
  }
});

test("pinned rays and hits satisfy the pick schema, whose samples reach the largest grid", () => {
  const ajv = new Ajv().addSchema(schema);
  const [ray, hit] = ["ray", "hit"].map(name => ajv.getSchema(`${schema.$id}#/$defs/${name}`)!);
  for (const { rays } of fixture.cases) {
    for (const row of rays) {
      expect(ray!({ origin: row.origin, direction: row.direction })).toBe(true);
      if (row.hit) expect(hit!(row.hit)).toBe(true);
    }
  }
  expect(hit!({ position: [0, 0, 0], coordinates: [0, 0], sample: [128, 128] })).toBe(true);
  expect(hit!({ position: [0, 0, 0], coordinates: [0, 0], sample: [129, 0] })).toBe(false);
});
