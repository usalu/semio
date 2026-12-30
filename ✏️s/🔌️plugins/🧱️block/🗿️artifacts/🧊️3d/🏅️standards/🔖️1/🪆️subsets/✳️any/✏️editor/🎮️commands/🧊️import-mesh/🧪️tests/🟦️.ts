/** 🧮️ Independent oracle of the mesh import fixture: the browser host's own byte-file parser, portable document bound and
 * fault statements, and Three.js as the reader of the inline mesh. */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "bun:test";
import { Mesh } from "three";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { parseByteFileUrl } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { PORTABLE_DOCUMENT_FILE_MAXIMUM_BYTES } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🗃️portable-document-archive/🟦️.ts";
import { ModelFault } from "../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts";

type Row = { id: string; name: string; payload: string; refusal?: string; representation?: { urlPrefix: string; stored: boolean } };
const fixture = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "🔣️.json"), "utf8")) as { limits: { fileBytes: number; inlineBytes: number }; rows: Row[] };
const hostRefusals: Record<string, ModelFault["fault"]> = { MeshUnsupported: "unsupported", MeshDamaged: "malformed", MeshNeedsFile: "external", MeshEmpty: "empty", MeshTooLarge: "too-large" };

describe("mesh import fixture", () => {
  it("accepts exactly the byte files the host can name and keep in a document", () => {
    for (const row of fixture.rows.filter((row) => row.payload.startsWith("semio-blob:") && /\.(?:glb|gltf|obj|stl|ply)$/iu.test(row.name))) {
      const file = parseByteFileUrl(row.payload);
      expect(file !== null && file.byteSize <= fixture.limits.fileBytes).toBe(row.representation !== undefined);
    }
    expect(fixture.limits.fileBytes).toBeLessThanOrEqual(PORTABLE_DOCUMENT_FILE_MAXIMUM_BYTES);
  });

  it("answers every fault statement of the host converter", () => {
    for (const row of fixture.rows.filter((row) => row.payload.startsWith("semio-refused:"))) {
      const [, fault, detail] = row.payload.split(":");
      expect(new ModelFault(fault as ModelFault["fault"], detail).statement).toBe(row.payload.slice("semio-refused:".length));
      expect(hostRefusals[row.refusal!]).toBe(fault as ModelFault["fault"]);
    }
  });

  it("holds an inline mesh Three.js reads and an inline size one representation edit can carry", () => {
    const row = fixture.rows.find((row) => row.id === "inline-obj")!;
    const mesh = new OBJLoader().parse(Buffer.from(row.payload.split(",")[1]!, "base64").toString("utf8")).children[0] as Mesh;
    expect(mesh.geometry.getAttribute("position").count).toBe(3);
    expect(Math.ceil(fixture.limits.inlineBytes / 3) * 4 + row.representation!.urlPrefix.length).toBeLessThanOrEqual(1_000_000);
  });
});
