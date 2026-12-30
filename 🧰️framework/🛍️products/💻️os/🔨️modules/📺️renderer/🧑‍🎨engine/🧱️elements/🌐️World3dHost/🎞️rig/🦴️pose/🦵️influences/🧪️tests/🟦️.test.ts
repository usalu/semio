/** 🦵️ Skin channels preserve vertex and expanded-corner order against Three.js attributes. */
import { expect, test } from "bun:test";
import { BufferGeometry, Float32BufferAttribute, Uint16BufferAttribute } from "three";
import { bindWorldSkinInfluences } from "../🟦️.ts";
import { geometryFromMesh } from "../../../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import fixture from "./influences.json";

const ordered = (values: number[], order: number[]) => order.flatMap(index => values.slice(index * 4, index * 4 + 4));

test("binds paired influences in vertex order and gathers expanded corners", () => {
  for (const order of [null, fixture.order]) {
    const geometry = new BufferGeometry();
    const joints = Uint32Array.from(fixture.joints);
    const weights = Float32Array.from(fixture.weights);
    bindWorldSkinInfluences(geometry, 3, order, joints, weights);
    const expectedJoints = new Uint16BufferAttribute(order ? ordered(fixture.joints, order) : fixture.joints, 4);
    const expectedWeights = new Float32BufferAttribute(order ? ordered(fixture.weights, order) : fixture.weights, 4);
    expect(Array.from(geometry.getAttribute("skinIndex").array)).toEqual(Array.from(expectedJoints.array));
    expect(Array.from(geometry.getAttribute("skinWeight").array)).toEqual(Array.from(expectedWeights.array));
    expect(geometry.getAttribute("skinIndex").itemSize).toBe(4);
    expect(geometry.getAttribute("skinWeight").itemSize).toBe(4);
    if (order === null) expect(geometry.getAttribute("skinWeight").array).toBe(weights);
    else expect(geometry.getAttribute("skinWeight").array).not.toBe(weights);
    geometry.dispose();
  }
});

test("mesh expansion carries skin channels with the positions they deform", () => {
  const mesh = {
    positions: [0, 0, 0, 1, 0, 0, 0, 1, 0], normals: [], indices: fixture.order,
    joints: fixture.joints, weights: fixture.weights,
    attributes: { normal: { domain: "corner" as const, semantic: "normal" as const, interpolation: "linear" as const, values: [[0, 0, 1], [0, 0, 1], [0, 0, 1]] } },
  };
  const geometry = geometryFromMesh(mesh);
  expect(Array.from(geometry.getAttribute("position").array)).toEqual([0, 1, 0, 0, 0, 0, 1, 0, 0]);
  expect(Array.from(geometry.getAttribute("skinIndex").array)).toEqual(ordered(fixture.joints, fixture.order));
  expect(Array.from(geometry.getAttribute("skinWeight").array)).toEqual(ordered(fixture.weights, fixture.order));
  geometry.dispose();
});

test("rejects incomplete or invalid influences without adding partial attributes", () => {
  const invalid: [ArrayLike<number> | undefined, ArrayLike<number> | undefined][] = [
    [fixture.joints, undefined], [undefined, fixture.weights],
    [fixture.joints.slice(1), fixture.weights], [fixture.joints, fixture.weights.slice(1)],
    [[-1, ...fixture.joints.slice(1)], fixture.weights], [[65536, ...fixture.joints.slice(1)], fixture.weights],
    [[0.5, ...fixture.joints.slice(1)], fixture.weights], [fixture.joints, [NaN, ...fixture.weights.slice(1)]],
    [fixture.joints, [-0.1, ...fixture.weights.slice(1)]],
  ];
  for (const [joints, weights] of invalid) {
    const geometry = new BufferGeometry();
    expect(() => bindWorldSkinInfluences(geometry, 3, null, joints, weights)).toThrow();
    expect(geometry.hasAttribute("skinIndex")).toBe(false);
    expect(geometry.hasAttribute("skinWeight")).toBe(false);
  }
  for (const order of [[3], [-1], [1.5]]) {
    const geometry = new BufferGeometry();
    expect(() => bindWorldSkinInfluences(geometry, 3, order, fixture.joints, fixture.weights)).toThrow();
    expect(geometry.hasAttribute("skinIndex")).toBe(false);
    expect(geometry.hasAttribute("skinWeight")).toBe(false);
  }
  const empty = new BufferGeometry();
  bindWorldSkinInfluences(empty, 3, null, undefined, undefined);
  expect(empty.hasAttribute("skinIndex")).toBe(false);
});
