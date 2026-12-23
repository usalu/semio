/** 🧪️ Checks the shared image-size vectors against Node's own base64 and the limits declared by their owning sources. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import sharp from "sharp";
import fixture from "./fixture.json";
import overBudget from "./over-budget-png.json";

const root = resolve(import.meta.dir, "../../../../../../../../../../../../../..");
const constant = (path: string, name: string) => {
  const declared = new RegExp(`pub const ${name}: usize = ([^;]+);`, "u").exec(readFileSync(resolve(root, path), "utf8"))![1]!;
  const factor = (text: string): number => (text.includes("::EDIT_MAXIMUM_BYTES") ? constant("🧰️framework/🔨️modules/📡️replication/🆔️ids/🦀️.rs", "EDIT_MAXIMUM_BYTES") : Number(text.replaceAll("_", "")));
  return declared.split("+").reduce((sum, term) => sum + term.split("*").reduce((product, text) => product * factor(text.trim()), 1), 0);
};

describe("📏️ image size admission", () => {
  test("the fixture's limits are the owning constants", () => {
    const archive = constant("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🧬️schema/🦀️.rs", "DOCUMENT_ARCHIVE_MAXIMUM_BYTES");
    const operation = constant("🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🦀️.rs", "DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES");
    expect([archive, operation, (archive / 4) * 3, operation - 4096]).toEqual([fixture.archiveBytes, fixture.syncOperationBytes, fixture.imageBytesBudget, fixture.syncableImageBytes]);
  });

  test("the refused import's PNG really is one over-budget image", async () => {
    const { data, info } = await sharp(Buffer.from(overBudget.base64, "base64")).raw().toBuffer({ resolveWithObject: true });
    expect([info.width, info.height, info.channels]).toEqual([overBudget.width, overBudget.height, 4]);
    expect(data.toString("base64").length).toBeGreaterThan(fixture.imageBytesBudget);
  });

  test("every case follows the real base64 length", () => {
    for (const row of fixture.cases) {
      const after = row.heldBytes - ((row as { releasedBytes?: number }).releasedBytes ?? 0) + Buffer.alloc(row.rawBytes).toString("base64").length;
      const admitted = after <= fixture.imageBytesBudget || after <= row.heldBytes;
      expect([admitted, !admitted || row.rawBytes > fixture.syncableImageBytes], `${row.entry} ${row.rawBytes}`).toEqual([row.admitted, row.noticed]);
    }
  });
});

test("📏️ a resize releases only an image no other layer shows, by Sharp's real extents", async () => {
  const { from, to, cases } = fixture.resize;
  const encoded = async (image: ReturnType<typeof sharp>) => (await image.raw().toBuffer()).toString("base64").length;
  const source = { create: { ...from, channels: 4 as const, background: "#ffffff" } };
  const old = await encoded(sharp(source));
  const height = ((fixture.imageBytesBudget / 4) * 3) / 4 / to.width;
  const grown = await encoded(sharp(await sharp(source).png().toBuffer()).resize(to.width, height));
  expect(grown).toBe(fixture.imageBytesBudget);
  const dot = Buffer.alloc(4).toString("base64").length;
  for (const row of cases) {
    const held = old + row.onePixelImages * dot;
    const after = held - (row.twin ? 0 : old) + grown;
    expect([held, after <= fixture.imageBytesBudget || after <= held], row.name).toEqual([row.heldBytes, row.admitted]);
  }
});
