import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import sharp from "sharp";
import Ajv from "ajv";

const validate = new Ajv().compile({
  type: "object",
  required: ["source"],
  properties: { source: { type: "integer", minimum: 0 } },
});

const law = JSON.parse(await readFile(process.argv[2], "utf8"));
for (const test of law.cases) {
  const decoded = await Promise.all(test.images.map(async (name) => {
    const uri = law[name];
    try {
      const { info } = await sharp(Buffer.from(uri.split(",")[1], "base64")).raw().toBuffer({ resolveWithObject: true });
      assert.deepEqual([info.width, info.height], [4, 2]);
      return (await sharp(Buffer.from(uri.split(",")[1], "base64")).metadata()).format;
    } catch (error) {
      if (name !== "unreadable") throw error;
      return undefined;
    }
  }));
  const image = decoded[test.extension] === "webp"
    ? test.extension
    : decoded[test.core] ? test.core : null;
  assert.equal(image, test.expected, test.name);
  const source = test.extension === null ? {} : { source: test.extension };
  const finding = !validate(source)
    ? "invalid-webp-source"
    : source.source >= test.images.length ? "missing-reference" : undefined;
  assert.equal(finding, test.finding, test.name);
}
console.log(law.cases.length + " WebP fallback cases matched independent image decoding");
