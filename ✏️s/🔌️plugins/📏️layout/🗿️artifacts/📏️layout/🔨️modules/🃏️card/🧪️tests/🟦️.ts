import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { createCanvas, DOMMatrix, loadImage } from "@napi-rs/canvas";
import Ajv2020 from "ajv/dist/2020";
import sharp from "sharp";
import { test } from "bun:test";
import schema from "../🧬️schema/🔣️.json";
import canonical from "../🧫️fixtures/🔣️canonical.json";
import placements from "../🧫️fixtures/🔣️placement.json";
import refused from "../🧫️fixtures/🔣️refused.json";
import { CardContentError, canonicalCardContent, cardPlacement, parseCardContent } from "../🟦️.ts";

test("content is canonical and JSON.parse agrees", () => {
  for (const [input, expected] of Object.entries(canonical)) {
    assert.equal(canonicalCardContent(parseCardContent(input)), expected, input);
    if (input) assert.deepEqual(JSON.parse(expected), JSON.parse(input, (_, value) => (Object.is(value, -0) ? 0 : value)));
  }
  for (const [input, reason] of Object.entries(refused)) {
    assert.throws(() => parseCardContent(input), (error) => error instanceof CardContentError && error.reason === reason, input);
  }
});

test("placement agrees with DOMMatrix", () => {
  for (const [input, expected] of Object.entries(placements)) {
    const [w, h, x, y, width, height, rotation] = input.split(" ").map(Number) as [number, number, number, number, number, number, number];
    const own = cardPlacement([w, h], x, y, width, height, rotation);
    const oracle = new DOMMatrix().translate(x + width / 2, y + height / 2).rotate((rotation * 180) / Math.PI).translate(-width / 2, -height / 2).scale(width / w, height / h);
    const theirs = [oracle.a, oracle.b, oracle.c, oracle.d, oracle.e, oracle.f];
    expected.split(" ").map(Number).forEach((value, index) => {
      assert.ok(Math.abs(own[index]! - value) < 1e-9, input);
      assert.ok(Math.abs(theirs[index]! - value) < 1e-4, `${input}: ${theirs}`);
    });
  }
});

test("the schema compiles and admits a drawing", () => {
  const validate = new Ajv2020({ strict: false }).compile(schema);
  const path = { type: "path", segments: [{ type: "move", to: [0, 0] }, { type: "close" }], rule: "nonzero", fill: [0, 0, 0, 1] };
  assert.ok(validate({ size: [1, 1], nodes: [path] }), JSON.stringify(validate.errors));
  assert.ok(!validate({ size: [1, 1], nodes: [{ ...path, gradient: {} }] }));
});

const folder = process.env.SEMIO_CARD_SVG;
test.skipIf(!folder)("two renderers agree on every card drawing made of paths", async () => {
  for (const name of readdirSync(folder!).filter((file) => file.endsWith(".svg"))) {
    const source = readFileSync(`${folder}/${name}`);
    if (source.includes("<image")) continue;
    const { data, info } = await sharp(source).flatten({ background: "white" }).removeAlpha().raw().toBuffer({ resolveWithObject: true });
    const canvas = createCanvas(info.width, info.height);
    const context = canvas.getContext("2d");
    context.fillStyle = "white";
    context.fillRect(0, 0, info.width, info.height);
    context.drawImage(await loadImage(source), 0, 0);
    const skia = context.getImageData(0, 0, info.width, info.height).data;
    let error = 0;
    for (let pixel = 0; pixel < info.width * info.height; pixel++) for (let channel = 0; channel < 3; channel++) error += Math.abs(data[pixel * 3 + channel]! - skia[pixel * 4 + channel]!);
    assert.ok(error / data.length / 255 < 0.01, `${name}: ${error / data.length / 255}`);
  }
});
