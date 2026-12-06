import { Model, hashModelPrimitives } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { ModelSpace } from "@semio-tech/s-spatial-kernel-ts/geometry/model-space";
import { applyLinkedEdit, cadNoticeOf, snapshotGeometry, transferPrimitives } from "@semio-tech/s-spatial-kernel-ts/geometry/linked-edit";
import fixture from "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🔗️linked-editing/🔣️.json";

const empty = { anchors: [], vertices: [], edges: [], wires: [], faces: [], shells: [], solids: [] };
const modelOf = (g: object) => Model.fromJSON({ schema: "spatial.model", revision: 0, objects: [], geometry: { ...empty, ...g } } as never);
const out: Record<string, unknown> = {};
for (const scenario of fixture.cases as any[]) {
  const shape = modelOf(fixture.shape);
  const energy = transferPrimitives(shape, fixture.transfer.objects.map((w: any) => w.face), fixture.transfer.idPrefix);
  for (const kind of ["vertices", "edges", "wires", "faces"] as const) for (const row of scenario.extras?.energy?.[kind] ?? []) (energy[kind] as any)[row.id] = row;
  const space = new ModelSpace();
  space.link("shape", shape);
  space.link("energy", energy);
  const before = Object.fromEntries(Object.entries(space.models).map(([id, m]) => [id, snapshotGeometry(m)]));
  const outcome = applyLinkedEdit(space, scenario.origin, { kind: "translatePrimitives", moves: scenario.edit.moves });
  const leaves: Record<string, unknown> = {};
  for (const [id, model] of Object.entries(space.models)) {
    const b = before[id]!;
    const moveVertex: Record<string, number[]> = {};
    for (const v of Object.values(model.vertices)) {
      const o = b.vertices[v.id]!.position;
      if (v.position.some((c, i) => c !== o[i])) moveVertex[v.id] = v.position.map((c) => Math.round(c * 1e9) / 1e9);
    }
    const replaceCurve = Object.values(model.edges).filter((e: any) => e.vertexIds.some((vid: string) => vid in moveVertex)).map((e: any) => e.id).sort();
    const replaceSurface = Object.values(model.faces).filter((f: any) => JSON.stringify(f.surface) !== JSON.stringify(b.faces[f.id]!.surface)).map((f: any) => f.id).sort();
    if (Object.keys(moveVertex).length) leaves[id] = { moveVertex, replaceCurve, replaceSurface };
  }
  out[scenario.id] = { leaves, notices: outcome.warnings.map(cadNoticeOf) };
}
console.log(JSON.stringify(out, null, 1));
