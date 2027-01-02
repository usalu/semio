/** 🕸️ Relates the neutral still-WebP policy to native and Sharp codec fixtures. */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import sharp from "sharp";
import schema from "./🧫️fixtures/still-policy.schema.json";
import policy from "./🧫️fixtures/still-policy.json";
import corpus from "./🧫️fixtures/🔣️.json";

test("the declared codec cases are unique, complete and structurally valid", () => {
 const validate = new Ajv2020({strict:true}).compile(schema);
 expect(validate(policy)).toBe(true);
 expect(new Set(policy.cases.map(row => row.name)).size).toBe(policy.cases.length);
 expect(policy.cases.filter(row => row.expected === "decode").map(row => row.name)).toEqual(corpus.cases.map(row => row.name));
 expect(policy.cases.filter(row => row.expected === "refuse").map(row => row.name)).toEqual(corpus.refused.map(row => row.name));
});

test("Sharp reproduces all declared still pixel references", async () => {
 for (const row of corpus.cases) {
  const encoded = Buffer.from(row.base64, "base64");
  expect(encoded.subarray(0,4).toString()).toBe("RIFF");
  expect(encoded.subarray(8,12).toString()).toBe("WEBP");
  const {data,info} = await sharp(encoded,{ignoreIcc:true}).toColourspace("srgb").ensureAlpha().raw().toBuffer({resolveWithObject:true});
  expect([info.width,info.height]).toEqual([row.width,row.height]);
  expect(data.equals(Buffer.from(row.rgba,"base64"))).toBe(true);
 }
});
