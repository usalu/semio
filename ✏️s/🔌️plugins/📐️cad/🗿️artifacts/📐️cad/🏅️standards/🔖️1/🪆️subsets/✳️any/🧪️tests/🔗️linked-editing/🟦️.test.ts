import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Model, hashModelPrimitives } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { ModelSpace } from "@semio-tech/s-spatial-kernel-ts/geometry/model-space";
import { fnv1a128Hex } from "@semio-tech/s-spatial-kernel-ts/geometry";
import { MODELS_UNLINKED_CODE, applyLinkedEdit, transferPrimitives } from "@semio-tech/s-spatial-kernel-ts/geometry/linked-edit";
import fixture from "../🧫️fixtures/🔗️linked-editing/🔣️.json";
import schema from "../🧫️fixtures/🔗️linked-editing/📋️schema.json";

type Geometry = (typeof fixture)["shape"];
const emptyGeometry = { anchors: [], vertices: [], edges: [], wires: [], faces: [], shells: [], solids: [] };
const modelOf = (geometry: Partial<Geometry>): Model => Model.fromJSON({ schema: "spatial.model", revision: 0, objects: [], geometry: { ...emptyGeometry, ...geometry } } as never);
const prefix = fixture.transfer.idPrefix;
const walls = fixture.transfer.objects;

function spaceFor(extras?: Geometry): ModelSpace {
  const shape = modelOf(fixture.shape);
  const energy = transferPrimitives(shape, walls.map((wall) => wall.face), prefix);
  for (const kind of ["vertices", "edges", "wires", "faces"] as const) for (const row of extras?.[kind] ?? []) (energy[kind] as Record<string, unknown>)[row.id] = row;
  const space = new ModelSpace();
  space.link("shape", shape);
  space.link("energy", energy);
  return space;
}

test("the fixture satisfies its schema", () => {
  expect(new Ajv({ strict: false }).compile(schema)(fixture)).toBe(true);
});

test("fnv1a128Hex matches the published 128-bit vectors", () => {
  expect(fnv1a128Hex("")).toBe("6c62272e07bb014262b821756295c58d");
  expect(fnv1a128Hex("a")).toBe("d228cb696f1a8caf78912b704e4a8964");
  expect(fnv1a128Hex("foobar")).toBe("343e1662793c64bf6f0d3597ba446f18");
});

test("primitive hashes equal the language-agnostic vectors", () => {
  const hashes = hashModelPrimitives(modelOf(fixture.shape));
  const all = { ...hashes.vertex, ...hashes.edge, ...hashes.wire, ...hashes.face, ...hashes.shell, ...hashes.solid };
  for (const [id, wanted] of Object.entries(fixture.hashVectors)) expect(all[id]).toBe(wanted);
});

test("hashes ignore ids and attributes", () => {
  const shape = modelOf(fixture.shape);
  const copy = transferPrimitives(shape, ["face-south"], "copy:");
  expect(hashModelPrimitives(copy).face?.["copy:face-south"]).toBe(hashModelPrimitives(shape).face?.["face-south"]!);
  const [first, second] = fixture.attributeIndependence.attributes;
  const hashesWith = (attributes: object) => {
    const model = modelOf(fixture.shape);
    model.objects["wall"] = { id: "wall", typology: "t", primitives: { surface: fixture.attributeIndependence.primitiveId }, attributes } as never;
    return hashModelPrimitives(model);
  };
  expect(hashesWith(first!)).toEqual(hashesWith(second!));
});

for (const scenario of fixture.cases) {
  test(`linked editing: ${scenario.id}`, () => {
    const extras = (scenario as { extras?: { energy?: Geometry } }).extras?.energy;
    const space = spaceFor(extras);
    const before = Object.fromEntries(Object.keys(space.models).map((id) => [id, hashModelPrimitives(space.models[id]!)]));
    const outcome = applyLinkedEdit(space, scenario.origin, { kind: "translatePrimitive", primitiveId: scenario.edit.primitiveId, delta: scenario.edit.delta as [number, number, number] });
    const after = Object.fromEntries(Object.keys(space.models).map((id) => [id, hashModelPrimitives(space.models[id]!)]));
    for (const [modelId, ids] of Object.entries(scenario.expect.edited)) expect(outcome.edited.filter((row) => row.modelId === modelId).map((row) => row.primitiveId).sort()).toEqual([...ids].sort());
    for (const [modelId, positions] of Object.entries(scenario.expect.positions)) {
      for (const [vertexId, wanted] of Object.entries(positions)) {
        const actual = space.models[modelId]!.vertices[vertexId]!.position;
        wanted.forEach((value, axis) => expect(actual[axis]).toBeCloseTo(value, 9));
      }
    }
    const faceOf = (wall: string) => `${prefix}${walls.find((entry) => entry.id === wall)!.face}`;
    for (const wall of scenario.expect.changedWalls) expect(after.energy!.face?.[faceOf(wall)]).not.toBe(before.energy!.face?.[faceOf(wall)]!);
    for (const wall of scenario.expect.unchangedWalls) expect(after.energy!.face?.[faceOf(wall)]).toBe(before.energy!.face?.[faceOf(wall)]!);
    expect(outcome.warnings.map((warning) => ({ model: warning.modelId, origin: warning.originModelId, code: warning.code, primitiveIds: [...warning.primitiveIds].sort() }))).toEqual(scenario.expect.warnings.map((warning) => ({ ...warning, primitiveIds: [...warning.primitiveIds].sort() })));
    if (scenario.expect.warnings.length === 0) for (const wall of walls) expect(after.energy!.face?.[`${prefix}${wall.face}`]).toBe(after.shape!.face?.[wall.face]!);
    for (const warning of outcome.warnings) {
      expect(warning.code).toBe(MODELS_UNLINKED_CODE);
      expect(warning.message.native.en).toContain("no longer linked");
      expect(warning.message.native.de).toContain("nicht mehr verknüpft");
    }
  });
}

test("an unknown primitive or model is an error", () => {
  const space = spaceFor();
  expect(() => applyLinkedEdit(space, "shape", { kind: "translatePrimitive", primitiveId: "nope", delta: [1, 0, 0] })).toThrow();
  expect(() => applyLinkedEdit(space, "ghost", { kind: "translatePrimitive", primitiveId: "ev1", delta: [1, 0, 0] })).toThrow();
});
