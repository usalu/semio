/** 🌲️ Opens the authored concrete forest after a different gallery entry. */
import assert from "node:assert/strict";
import type { Journey, Kit, Seat } from "../lowpoly-journeys.ts";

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

export default (kit: Kit): Record<string, Journey> => {
  const openHouse = async (seat: Seat) => {
    const picker = seat.page.locator('[id="playground.navbar.fixture"]');
    await picker.click();
    await seat.page.getByRole("option", { name: /house|haus/iu }).first().click();
    await kit.until("house example", async () => (await kit.scene(seat)).instances.length > 1);
  };

  const forestTransfer = async (seat: Seat) => {
    const state = await kit.scene(seat);
    if (state.instances.length !== 1) return null;
    const instance = state.instances[0]!;
    const transfer = state.meshes.get(instance.meshId);
    return transfer ? { instance, transfer } : null;
  };

  const openForest = async (seat: Seat) => {
    const { label } = await import(join(kit.root, source, "🟦️.ts"));
    const authored: ForestSource = await Bun.file(join(kit.root, source, "🖼️assets", "🧊️.mesh.json")).json();
    const extent = (values: number[]) => Math.max(...values) - Math.min(...values);
    const authoredExtents = [0, 1, 2].map(axis => extent(authored.vertices.map(vertex => vertex.position[axis]!)));
    await openHouse(seat);
    const picker = seat.page.locator('[id="playground.navbar.fixture"]');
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
    return authored;
  };

  const documentAction = async (seat: Seat, action: "export" | "import") => {
    const labels = {
      en: { export: "Export Document", import: "Import Document" },
      de: { export: "Dokument exportieren", import: "Dokument importieren" },
    };
    await seat.page.keyboard.press("Escape");
    await seat.page.locator(kit.MODEL).first().focus();
    await seat.page.keyboard.press("ControlOrMeta+p");
    const input = seat.page.locator('[role="dialog"] [data-slot="command-input"]').first();
    await input.fill(labels[seat.lang][action]);
    await seat.page.locator(`[role="option"][data-command-item-id$="editor.${action}ArtifactDocument"]`).click({ timeout: 20_000 });
  };

  const importForestText = async (seat: Seat, authored: ForestSource, bytes: Buffer, name: string) => {
    seat.picker = { name, bytes };
    seat.notes.push(`opened the native text import with ${bytes.length} bytes`);
    assert.equal(await kit.matrix.clickCommandRow(seat.page, "loadMeshRequest"), "ok");
    const mode = await kit.matrix.fillStagedArgument(seat.page, "mode", "replace", "");
    const replaceLabels = ["mode=replace", "mode=Replace scene", "mode=Szene ersetzen"];
    assert(replaceLabels.some(label => String(mode).startsWith(label)), `replace mode was ${mode}`);
    const { transfer } = await kit.timed(seat, "reopen the forest native text", async () => {
      assert.equal(await kit.matrix.submitStagedVerb(seat.page, "loadMeshRequest"), "ok");
      seat.notes.push(`submitted native text import; chooser completed: ${seat.picker === null}`);
    }, () => kit.until("the imported native forest mesh", async () => {
      const restored = await forestTransfer(seat);
      return restored?.transfer.faceIds && new Set(restored.transfer.faceIds).size === authored.faces.length ? restored : null;
    }, 90_000));
    assert.equal(seat.picker, null);
    assertForestTransfer(authored, transfer);
    await kit.rendered(seat);
  };

  return {
    "standalone-concrete-forest": async seat => {
      await kit.boot(seat);
      await openHouse(seat);
      seat.notes.push("first rendered the house example");
      const folder = join(kit.root, source, "🖼️assets");
      const authored: ForestSource = await Bun.file(join(folder, "🧊️.mesh.json")).json();
      const text = Bun.file(kit.option("forest-text") ?? join(folder, "🗣️.dsl.semio"));
      await importForestText(seat, authored, Buffer.from(await text.arrayBuffer()), "standalone-concrete-forest.txt");
      await kit.shot(seat, "standalone-concrete-forest");
    },

    "gallery-concrete-forest": async seat => {
      await kit.boot(seat);
      const authored = await openForest(seat);
      await kit.rendered(seat);
      const { instance, transfer } = await kit.until("the drawn forest mesh", () => forestTransfer(seat));
      assertForestTransfer(authored, transfer);
      const selection = await kit.pickObject(seat);
      assert.deepEqual(selection.selectedIds, [instance.id], "the forest opens for selection in the editor");
      await kit.shot(seat, "gallery-concrete-forest");
    },

    "gallery-concrete-forest-text": async seat => {
      await kit.boot(seat);
      const authored = await openForest(seat);
      const waiting = seat.page.waitForEvent("download", { timeout: 60_000 });
      void waiting.catch(() => undefined);
      const download = await kit.timed(seat, "export the forest native text",
        () => kit.command(seat, "exportMesh", { format: "txt" }), () => waiting);
      assert(download.suggestedFilename().endsWith(".txt"));
      const path = join(seat.out, "concrete-forest-native.txt");
      await download.saveAs(path);
      const bytes = Buffer.from(await Bun.file(path).arrayBuffer());
      const text = bytes.toString("utf8");
      assert.match(text, /^semio lowpoly\.lowpoly\.dsl v1\r?\n/u);
      assert.match(text, /\bmesh-state\s*=/u);

      await kit.closePanels(seat);
      await openHouse(seat);
      await importForestText(seat, authored, bytes, "concrete-forest-native.txt");
      await kit.shot(seat, "gallery-concrete-forest-text");
    },

    "gallery-concrete-forest-archive": async seat => {
      await kit.boot(seat);
      const authored = await openForest(seat);
      const waiting = seat.page.waitForEvent("download", { timeout: 60_000 });
      void waiting.catch(() => undefined);
      const download = await kit.timed(seat, "export the forest document", () => documentAction(seat, "export"), () => waiting);
      const name = "concrete-forest.semio-archive";
      assert(download.suggestedFilename().endsWith(".semio-archive"));
      const path = join(seat.out, name);
      await download.saveAs(path);
      const bytes = Buffer.from(await Bun.file(path).arrayBuffer());
      assert(bytes.length > 0, "the native archive is empty");
      await openHouse(seat);
      seat.picker = { name, bytes };
      const { transfer } = await kit.timed(seat, "reopen the forest archive", () => documentAction(seat, "import"), () => kit.until(
        "the imported forest mesh",
        async () => {
          const restored = await forestTransfer(seat);
          return restored?.transfer.faceIds && new Set(restored.transfer.faceIds).size === authored.faces.length ? restored : null;
        },
        90_000,
      ));
      assertForestTransfer(authored, transfer);
      await kit.rendered(seat);
      await kit.shot(seat, "gallery-concrete-forest-archive");
    },
  };
};
