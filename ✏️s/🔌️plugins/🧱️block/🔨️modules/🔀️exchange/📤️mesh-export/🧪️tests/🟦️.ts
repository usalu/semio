/** 🧮️ Independent oracle of the mesh export fixture: Three.js counts the triangles of its inline meshes, and every mesh the host
 * is asked for is a byte file or one the page publishes. */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "bun:test";
import type { Mesh } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { MESH_DELIVERY_CATALOG } from "@semio-tech/framework/assets/mesh";
import { parseByteFileUrl } from "../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";

type Case = { id: string; representations: string[]; hidden: string[]; selected: string[]; active: string | null; triangles?: number; reference?: string };
const fixture = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "🔣️.json"), "utf8")) as { representations: Record<string, string>; cases: Case[] };

Object.assign(globalThis, { ProgressEvent: globalThis.ProgressEvent ?? class extends Event {} });

async function triangles(id: string): Promise<number> {
  const document = Buffer.from(fixture.representations[id]!.split(",")[1]!, "base64");
  const { scene } = await new GLTFLoader().parseAsync(document.toString("utf8"), "");
  let count = 0;
  scene.traverse((child) => {
    const geometry = (child as Mesh).geometry;
    if (geometry) count += (geometry.index ?? geometry.getAttribute("position")).count / 3;
  });
  return count;
}

describe("mesh export fixture", () => {
  it("expects the triangles of exactly the representations each case shows", async () => {
    for (const row of fixture.cases.filter((row) => row.triangles !== undefined)) {
      const visible = row.representations.filter((id) => !row.hidden.includes(id));
      const chosen = row.active !== null && visible.includes(row.active) ? [row.active] : visible;
      let expected = 0;
      for (const id of chosen) expected += await triangles(id);
      expect(row.triangles).toBe(expected);
    }
  });

  it("asks the host only for byte files and page meshes", () => {
    for (const row of fixture.cases.filter((row) => row.reference !== undefined)) {
      const url = fixture.representations[row.reference!]!;
      expect(parseByteFileUrl(url) !== null || MESH_DELIVERY_CATALOG.some((entry) => entry.url === url)).toBe(true);
    }
  });
});
