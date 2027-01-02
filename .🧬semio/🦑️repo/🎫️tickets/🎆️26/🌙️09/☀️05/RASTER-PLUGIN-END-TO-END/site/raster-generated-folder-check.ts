/** 🧰️ Exercises the generated archive catalog admission against the shared neutral cases. */
import assert from "node:assert/strict";
import { resolve } from "node:path";
import fixture from "./raster-generated-folder.json";

const { recordGeneratedFolderCatalogV1 } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-catalog/📥️artifact/generated-folder.ts"));
const { localArtifactFolderPathV1 } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-catalog/📥️artifact/🟦️.ts"));
const dataDir = "/@browser";
const path = await localArtifactFolderPathV1(dataDir, fixture.documentId);
const { cases, ...identity } = fixture;
const document = { ...identity, storage: "folder", target: path };
const variants = {
  none: [],
  exact: [document],
  renamed: [{ ...document, name: "User renamed this" }],
  foreign: [{ ...document, schema: "different/native" }],
};

for (const law of cases) {
  let writes = 0;
  const head = {
    key: "scoped-head", format: 1, bytes: 42, savedAtMs: 550, generation: "fixture",
    path: law.change === "wrong-path" ? "/@browser/wrong" : path,
    documentId: law.change === "wrong-id" ? "another-document" : fixture.documentId,
    pendingPublication: law.change === "invalid-json" ? "{" : JSON.stringify(document),
    publicationState: law.change === "non-pending" ? "published" : "pending",
  };
  const publish = await recordGeneratedFolderCatalogV1(head, dataDir, {
    ready: () => law.change !== "unready",
    catalog: () => ({ documents: variants[law.existing as keyof typeof variants] }),
    record: async (mutation: unknown) => {
      writes++;
      assert.deepEqual(mutation, { mutation: "admitLocalDocument", ...document });
      return law.ack === "none" ? null : { documents: variants[law.ack as keyof typeof variants] };
    },
  });
  assert.deepEqual({ published: publish, writes }, { published: law.published, writes: law.writes }, JSON.stringify(law));
}
console.log(`${cases.length} generated folder cases passed`);
