import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { test } from "node:test";
import { librarySavedHeadV1 } from "./bim-browser-library-save.mjs";

const bytes = Buffer.from("authored archive");
const sha256 = createHash("sha256").update(bytes).digest("hex");
const saved = { id: "document-a", head: { revision: 3, bytes: bytes.length, sha256, savedAt: 17 },
  checkpoint: { bytes: bytes.length, sha256, savedAt: 17, actualSha256: sha256 } };

test("exact library head proves the same committed checkpoint", () => {
  assert.deepEqual(librarySavedHeadV1("document-a", saved), { key: "document-a", sha256, savedAtMs: 17, revision: 3 });
  assert.throws(() => librarySavedHeadV1("document-b", saved), /document changed/u);
});

test("missing and damaged checkpoints cannot stand in for the current library head", () => {
  for (const checkpoint of [null, { ...saved.checkpoint, sha256: "1".repeat(64) },
    { ...saved.checkpoint, actualSha256: "1".repeat(64) },
    { ...saved.checkpoint, bytes: bytes.length + 1 }, { ...saved.checkpoint, savedAt: 5 }]) {
    assert.throws(() => librarySavedHeadV1("document-a", { ...saved, checkpoint }), /exact checkpoint/u);
  }
  assert.throws(() => librarySavedHeadV1("document-a", { ...saved, head: null }), /committed library head/u);
});
