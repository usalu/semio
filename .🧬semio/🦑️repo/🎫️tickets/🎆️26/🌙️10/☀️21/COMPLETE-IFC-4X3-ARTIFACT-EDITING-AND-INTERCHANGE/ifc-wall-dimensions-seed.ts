/** 🧱 Derives the uncut wall from the pinned authored opening fixture. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";

export async function wallDimensionsSeed() {
  const opening = await readFile(new URL("./ifc-wall-opening-authored.ifc", import.meta.url));
  assert.equal(createHash("sha256").update(opening).digest("hex"), "8cb412ef254f709a8383558c32db17c78c50684cc97f7528f1e42e7a45ed4219");
  const source = opening.toString("utf8");
  const extra = /^#(?:2[6-9]|3[0-4])=.*;\r?\n/gmu;
  assert.equal([...source.matchAll(extra)].length, 9);
  return Buffer.from(source.replace(extra, ""));
}
