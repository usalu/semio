/** 🧪️ Kept documents and generated folder publications agree on one bounded storage address. */
import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { boundedLocalArtifactTextV1, localArtifactAdmissionV1, localArtifactFolderPathV1 } from "../🟦️.ts";
import fixture from "./folder-path.json" with { type: "json" };

for (const row of fixture.text) test(row.id, () => {
  const value = row.repeat === undefined ? row.value : String(row.value).repeat(row.repeat);
  expect(boundedLocalArtifactTextV1(value, row.allowEmpty)).toBe(row.valid);
});

const digest = createHash("sha256").update(fixture.documentId, "utf8").digest("hex");
for (const row of fixture.roots) test(row.id, async () => {
  expect(await localArtifactFolderPathV1(row.directory, fixture.documentId)).toBe(row.prefix + "/os/local-documents/" + digest);
});

test("reserves the complete staged storage suffix at the path limit", async () => {
  const room = 256 - fixture.suffix.length - "/os/local-documents/".length - digest.length;
  const root = "/" + "a".repeat(room - 1);
  const target = await localArtifactFolderPathV1(root, fixture.documentId);
  expect(target?.length).toBe(256 - fixture.suffix.length);
  expect(await localArtifactFolderPathV1(root + "a", fixture.documentId)).toBeNull();
  expect(await localArtifactFolderPathV1("", fixture.documentId)).toBeNull();
  expect(await localArtifactFolderPathV1(root, "\ud800")).toBeNull();
});

test("local Draw admission stores the same address as the keeper and preserves the archive bytes", async () => {
  const parent_pack = Uint8Array.from(fixture.archive.parent_pack), parent_spr = Uint8Array.from(fixture.archive.parent_spr);
  const input = {
    documentId: fixture.documentId, schema: "s.draw.drawing", name: "Übung",
    surface: { pluginId: "draw", appId: "editor" }, archive: { parent_pack, parent_spr, members: [] },
  };
  const path = await localArtifactFolderPathV1("/storage", input.documentId);
  const result = await localArtifactAdmissionV1(input, "/storage", 5);
  if ("refusal" in result) throw Error(result.refusal);
  expect(result.document).toEqual({ documentId: input.documentId, schema: input.schema, name: input.name, surface: input.surface, storage: "folder", target: path, admittedAtMs: 5 });
  expect(result.binding).toEqual({ kind: "folder", dataClass: "persistedLocalOnly", path });
  expect(decodeDocumentArchiveBytes(result.archive)).toEqual(input.archive);
});
