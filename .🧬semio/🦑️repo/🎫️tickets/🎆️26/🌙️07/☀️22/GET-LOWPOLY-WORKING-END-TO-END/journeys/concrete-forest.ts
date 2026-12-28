/** 🌲️ Opens the authored concrete forest after a different gallery entry. */
import assert from "node:assert/strict";
import type { Journey, Kit } from "../lowpoly-journeys.ts";

import { join } from "node:path";

const source = "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🌲️hexagonal-cut-concrete-forest-left";

type ForestSource = {
  vertices: { position: [number, number, number] }[];
  faces: { halfedge: number }[];
  halfedges: { vertex: number; face: number | null; uv: [number, number] }[];
};

type ForestTransfer = {
  positions: number[];
  uvs?: number[];
  indices: number[];
  vertexIds?: number[];
  faceIds?: number[];
};

/** 🍃️ Checks the rendered transfer against the authored vertices, face ownership and UV corners. */
export function assertForestTransfer(authored: ForestSource, transfer: ForestTransfer): void {
  const { positions, indices, vertexIds, faceIds, uvs } = transfer;
  assert(vertexIds && faceIds && uvs, "the forest must expose vertex IDs, face IDs and UV coordinates");
  assert.equal(positions.length, vertexIds.length * 3);
  assert.equal(uvs.length, vertexIds.length * 2);
  assert.equal(faceIds.length * 3, indices.length);
  assert.deepEqual([...new Set(vertexIds)].sort((a, b) => a - b), authored.vertices.map((_, id) => id));
  assert.deepEqual([...new Set(faceIds)].sort((a, b) => a - b), authored.faces.map((_, id) => id));
  for (const [slot, id] of vertexIds.entries()) {
    const expected = authored.vertices[id]!.position;
    for (const [axis, value] of expected.entries()) {
      assert(Math.abs(positions[slot * 3 + axis]! - value) < 1e-5, `forest vertex ${id} moved on axis ${axis}`);
    }
  }
  const corners = new Map<number, ForestSource["halfedges"]>();
  for (const edge of authored.halfedges) {
    if (edge.face === null) continue;
    const face = corners.get(edge.face) ?? [];
    face.push(edge);
    corners.set(edge.face, face);
  }
  for (const [corner, slot] of indices.entries()) {
    const face = faceIds[Math.floor(corner / 3)]!;
    const matches = corners.get(face)?.some(edge => edge.vertex === vertexIds[slot]
      && edge.uv.every((value, axis) => Math.abs(uvs[slot * 2 + axis]! - value) < 1e-5));
    assert(matches, `forest face ${face} lost the authored vertex or UV at corner ${corner}`);
  }
}

export default (kit: Kit): Record<string, Journey> => ({
  "gallery-concrete-forest": async seat => {
    const { label } = await import(join(kit.root, source, "🟦️.ts"));
    const authored: ForestSource = await Bun.file(join(kit.root, source, "🖼️assets", "🧊️.mesh.json")).json();
    const extent = (values: number[]) => Math.max(...values) - Math.min(...values);
    const authoredExtents = [0, 1, 2].map(axis => extent(authored.vertices.map(vertex => vertex.position[axis]!)));
    await kit.boot(seat);
    const picker = seat.page.locator('[id="playground.navbar.fixture"]');
    await picker.click();
    await seat.page.getByRole("option", { name: /house|haus/iu }).first().click();
    await kit.until("house example", async () => (await kit.scene(seat)).instances.length > 1);
    await picker.click();
    const forest = seat.page.getByRole("option", { name: label[seat.lang], exact: true });
    assert(await forest.count(), "the concrete forest gallery entry is absent");
    await kit.timed(seat, "open concrete forest", () => forest.first().click(), () => kit.until("concrete forest geometry", async () => {
      const state = await kit.scene(seat);
      if (state.instances.length !== 1) return false;
      const mesh = state.meshes.get(state.instances[0]!.meshId);
      if (!mesh || mesh.indices.length <= 100) return false;
      const extents = [0, 1, 2].map(axis => extent(mesh.positions.filter((_, offset) => offset % 3 === axis)));
      return extents.every((value, axis) => Math.abs(value - authoredExtents[axis]!) < 1e-3);
    }));
    await kit.rendered(seat);
    const { instance } = await kit.visibleTriangle(seat);
    const transfer = (await kit.scene(seat)).meshes.get(instance.meshId);
    assert(transfer, "the opened forest is missing its render transfer");
    assertForestTransfer(authored, transfer);
    const selection = await kit.pickObject(seat);
    assert.deepEqual(selection.selectedIds, [instance.id], "the forest opens for selection in the editor");
    await kit.shot(seat, "gallery-concrete-forest");
  },
});
