import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Model, hashModelPrimitives } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { ModelSpace } from "@semio-tech/s-spatial-kernel-ts/geometry/model-space";
import { fnv1a128Hex } from "@semio-tech/s-spatial-kernel-ts/geometry";
import { MODELS_UNLINKED_CODE, applyLinkedEdit, cadNoticeOf, commitDiffLinked, snapshotGeometry, transferPrimitives } from "@semio-tech/s-spatial-kernel-ts/geometry/linked-edit";
import type { CadNotice } from "@semio-tech/s-spatial-kernel-ts/geometry/linked-edit";
import fixture from "../🧫️fixtures/🔗️linked-editing/🔣️.json";
import schema from "../🧫️fixtures/🔗️linked-editing/📋️schema.json";

type Geometry = (typeof fixture)["shape"];
const emptyGeometry = { anchors: [], vertices: [], edges: [], wires: [], faces: [], shells: [], solids: [] };
const modelOf = (geometry: Partial<Geometry>): Model => Model.fromJSON({ schema: "spatial.model", revision: 0, objects: [], geometry: { ...emptyGeometry, ...geometry } } as never);
const prefix = fixture.transfer.idPrefix;
const walls = fixture.transfer.objects;

function leavesOf(space: ModelSpace, snapshots: Record<string, Model>): Record<string, unknown> {
  const leaves: Record<string, unknown> = {};
  for (const [id, model] of Object.entries(space.models)) {
    const was = snapshots[id]!;
    const moveVertex: Record<string, number[]> = {};
    for (const vertex of Object.values(model.vertices)) {
      const old = was.vertices[vertex.id]!.position;
      if (vertex.position.some((value, axis) => value !== old[axis])) moveVertex[vertex.id] = vertex.position.map((value) => Math.round(value * 1e9) / 1e9);
    }
    if (Object.keys(moveVertex).length === 0) continue;
    leaves[id] = {
      moveVertex,
      replaceCurve: Object.values(model.edges).filter((edge) => edge.vertexIds.some((vertexId) => vertexId in moveVertex)).map((edge) => edge.id).sort(),
      replaceSurface: Object.values(model.faces).filter((face) => JSON.stringify(face.surface) !== JSON.stringify(was.faces[face.id]!.surface)).map((face) => face.id).sort(),
    };
  }
  return leaves;
}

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
  for (const [id, wanted] of Object.entries(fixture.hashVectors)) expect(String(all[id])).toBe(wanted);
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
    const snapshots = Object.fromEntries(Object.entries(space.models).map(([id, model]) => [id, snapshotGeometry(model)]));
    const outcome = applyLinkedEdit(space, scenario.origin, { kind: "translatePrimitives", moves: scenario.edit.moves.map((move) => ({ primitiveId: move.primitiveId, delta: move.delta as [number, number, number] })) });
    const after = Object.fromEntries(Object.keys(space.models).map((id) => [id, hashModelPrimitives(space.models[id]!)]));
    for (const [modelId, ids] of Object.entries(scenario.expect.edited)) expect(outcome.edited.filter((row) => row.modelId === modelId).map((row) => row.primitiveId).sort()).toEqual([...ids].sort());
    for (const [modelId, positions] of Object.entries(scenario.expect.positions)) {
      for (const [vertexId, wanted] of Object.entries(positions as Record<string, readonly number[]>)) {
        const actual = space.models[modelId]!.vertices[vertexId]!.position;
        wanted.forEach((value, axis) => expect(actual[axis]).toBeCloseTo(value, 9));
      }
    }
    const faceOf = (wall: string) => `${prefix}${walls.find((entry) => entry.id === wall)!.face}`;
    for (const wall of scenario.expect.changedWalls) expect(after.energy!.face?.[faceOf(wall)]).not.toBe(before.energy!.face?.[faceOf(wall)]!);
    for (const wall of scenario.expect.unchangedWalls) expect(after.energy!.face?.[faceOf(wall)]).toBe(before.energy!.face?.[faceOf(wall)]!);
    expect(outcome.warnings.map((warning) => ({ model: warning.modelId, origin: warning.originModelId, code: String(warning.code), primitiveIds: [...warning.primitiveIds].sort() }))).toEqual(scenario.expect.warnings.map((warning) => ({ ...warning, primitiveIds: [...warning.primitiveIds].sort() })));
    expect(leavesOf(space, snapshots)).toEqual(scenario.expect.leaves);
    expect(outcome.warnings.map(cadNoticeOf)).toEqual(scenario.expect.notices as unknown as CadNotice[]);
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
  expect(() => applyLinkedEdit(space, "shape", { kind: "translatePrimitives", moves: [{ primitiveId: "nope", delta: [1, 0, 0] }] })).toThrow();
  expect(() => applyLinkedEdit(space, "ghost", { kind: "translatePrimitives", moves: [{ primitiveId: "ev1", delta: [1, 0, 0] }] })).toThrow();
});

test("the commit hook carries a vertex-move diff into linked models and keeps the history inverse", () => {
  const space = spaceFor();
  const shape = space.models.shape!;
  const energy = space.models.energy!;
  const diff = { vertices: { modified: [{ id: "v100", position: [5, 0, 0] }, { id: "v101", position: [5, 0, 3] }] } } as never;
  const { inverse, warnings } = commitDiffLinked(space, "shape", diff);
  expect(warnings).toEqual([]);
  expect(shape.vertices.v100!.position).toEqual([5, 0, 0]);
  expect(energy.vertices[`${prefix}v101`]!.position).toEqual([5, 0, 3]);
  expect(hashModelPrimitives(energy).face?.[`${prefix}face-east`]).toBe(hashModelPrimitives(shape).face?.["face-east"]!);
  const { warnings: back } = commitDiffLinked(space, "shape", inverse);
  expect(back).toEqual([]);
  expect(shape.vertices.v100!.position).toEqual([4, 0, 0]);
  expect(energy.vertices[`${prefix}v100`]!.position).toEqual([4, 0, 0]);
});

test("the commit hook reports unlinked models for a move that reaches foreign primitives", () => {
  const foreign = fixture.cases.find((entry) => entry.id === "unlinkable-edit-reaches-foreign-primitives") as { extras: { energy: Geometry } };
  const space = spaceFor(foreign.extras.energy);
  const { warnings } = commitDiffLinked(space, "shape", { vertices: { modified: [{ id: "v100", position: [5, 0, 0] }] } } as never);
  expect(warnings.map((warning) => warning.modelId)).toEqual(["energy"]);
  expect(warnings[0]!.message.native.de).toContain("nicht mehr verknüpft");
});
