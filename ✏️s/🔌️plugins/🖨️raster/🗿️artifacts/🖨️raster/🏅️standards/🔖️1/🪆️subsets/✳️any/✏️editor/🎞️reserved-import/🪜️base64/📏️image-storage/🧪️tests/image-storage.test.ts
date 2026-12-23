/** 🧪️ Checks the shared image-size vectors against Node's own base64 and the limits declared by their owning sources. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import sharp from "sharp";
import fixture from "./fixture.json";
import overBudget from "./over-budget-png.json";

const root = resolve(import.meta.dir, "../../../../../../../../../../../../../..");
const constant = (path: string, name: string) => {
  const declared = new RegExp(`pub const ${name}: usize = ([0-9_ *]+);`, "u").exec(readFileSync(resolve(root, path), "utf8"))![1]!;
  return declared.replaceAll("_", "").split("*").reduce((product, factor) => product * Number(factor), 1);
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
