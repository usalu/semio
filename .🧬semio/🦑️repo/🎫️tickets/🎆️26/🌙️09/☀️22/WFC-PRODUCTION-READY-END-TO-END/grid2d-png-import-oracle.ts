/** 🖼️ Verify the neutral PNG import vectors using Sharp's independent decoder. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import sharp from "sharp";

const table = await readFile(process.argv[2]!, "utf8");
const rows = table.trimEnd().split("\n").slice(1);
assert.deepEqual(rows.map(row => row.split("\t")[0]), ["ok", "palette", "extent", "invalid", "decode-limit"]);
for (const row of rows) {
  const [result, png, width, height, palette, indexBase64] = row.split("\t");
  const file = Buffer.from(png!, "base64");
  if (result === "invalid") {
    await assert.rejects(sharp(file).raw().toBuffer());
    continue;
  }
  const {data, info} = await sharp(file).ensureAlpha().raw().toBuffer({resolveWithObject: true});
  assert.equal(info.width, Number(width));
  assert.equal(info.height, Number(height));
  const distinct = new Set(Array.from({length: data.length / 4}, (_, index) => data.subarray(index * 4, index * 4 + 4).toString("hex")));
  if (result === "palette") {
    assert.equal(distinct.size, 272);
  } else if (result === "extent") {
    assert.equal(Math.max(info.width, info.height), 65);
  } else if (result === "ok") {
    const colors = palette!.split(",").map(hex => Buffer.from(hex, "hex"));
    const indices = Buffer.from(indexBase64!, "base64");
    assert.deepEqual(data, Buffer.concat([...indices].map(index => colors[index]!)));
  }
}
console.log("Sharp confirmed the five neutral PNG inputs and the exact tile palette including transparent and partially transparent entries.");
