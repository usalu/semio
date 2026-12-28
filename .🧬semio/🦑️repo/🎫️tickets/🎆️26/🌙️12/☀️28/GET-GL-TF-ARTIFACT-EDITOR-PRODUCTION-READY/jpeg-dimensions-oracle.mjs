import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import sharp from "sharp";

const file = process.argv[2];
if (process.argv.includes("--generate")) {
  const size = [7, 3];
  const options = { create: { width: size[0], height: size[1], channels: 3, background: "#2472a6" } };
  const baseline = await sharp(options).jpeg().toBuffer();
  const progressive = await sharp(options).jpeg({ progressive: true }).toBuffer();
  const frame = baseline.indexOf(Buffer.from([0xff, 0xc0]));
  assert.ok(frame > 2);
  const fill = (bytes, at) => Buffer.concat([bytes.subarray(0, at), Buffer.alloc(3, 0xff), bytes.subarray(at)]);
  const shortFrame = Buffer.from(baseline);
  shortFrame.writeUInt16BE(2, frame + 2);
  const examples = [
    ["baseline", baseline, size],
    ["progressive", progressive, size],
    ["fill-before-application", fill(baseline, 2), size],
    ["fill-before-frame", fill(baseline, frame), size],
    ["truncated-marker", Buffer.from([0xff, 0xd8, 0xff, 0xff]), null],
    ["short-frame-segment", shortFrame, null],
  ];
  const cases = examples.map(([name, bytes, expected]) => ({ name, base64: bytes.toString("base64"), expected }));
  await writeFile(file, JSON.stringify({ cases }, null, 2) + "\n");
}

const { cases } = JSON.parse(await readFile(file, "utf8"));
for (const test of cases) {
  const bytes = Buffer.from(test.base64, "base64");
  if (test.expected) {
    const { width, height } = await sharp(bytes).metadata();
    assert.deepEqual([width, height], test.expected, test.name);
  } else {
    await assert.rejects(() => sharp(bytes).metadata(), undefined, test.name);
  }
}
console.log("Sharp confirmed " + cases.length + " JPEG header cases.");
