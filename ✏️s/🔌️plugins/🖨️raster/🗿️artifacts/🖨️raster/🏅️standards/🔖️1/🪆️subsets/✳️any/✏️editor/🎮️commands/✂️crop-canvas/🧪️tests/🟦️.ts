/** 🧪️ The crop rows against the command schema and against what Sharp cuts out of the composited document. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import sharp from "sharp";

import schema from "../🧬️schema/🔣️.json";
import { cropChange } from "../🟦️";
import fixture from "./🧫️fixtures/🔣️.json";

const { canvas, layer, cases } = fixture;
const source = Buffer.from(Array.from({ length: layer.width * layer.height }, (_, at) => [(at % layer.width) * 60, Math.floor(at / layer.width) * 60, 200, 255]).flat());

async function composed(view: typeof canvas): Promise<Buffer> {
  const left = layer.x - layer.width / 2 - view.x;
  const top = layer.y - layer.height / 2 - view.y;
  const pad = 16;
  const sheet = await sharp({ create: { width: view.width + 2 * pad, height: view.height + 2 * pad, channels: 4, background: "#00000000" } })
    .composite([{ input: source, raw: { width: layer.width, height: layer.height, channels: 4 }, left: left + pad, top: top + pad }])
    .raw()
    .toBuffer();
  return sharp(sheet, { raw: { width: view.width + 2 * pad, height: view.height + 2 * pad, channels: 4 } })
    .extract({ left: pad, top: pad, width: view.width, height: view.height })
    .raw()
    .toBuffer();
}

test("every row commits, keeps or refuses as recorded", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  for (const { name, payload, expected } of cases) {
    const change = cropChange(payload, canvas);
    if (typeof expected === "object" && expected) {
      expect(validate(payload), name).toBe(true);
      expect(change, name).toEqual({ expected: canvas, canvas: expected });
    } else expect(change, name).toBe(expected as null);
  }
});

test("a crop inside the canvas shows Sharp's extract of the old composite", async () => {
  const [{ payload }] = cases as [(typeof cases)[number]];
  const whole = await composed(canvas);
  const extracted = await sharp(whole, { raw: { width: canvas.width, height: canvas.height, channels: 4 } })
    .extract({ left: payload.x - canvas.x, top: payload.y - canvas.y, width: payload.width, height: payload.height })
    .raw()
    .toBuffer();
  expect(await composed(payload)).toEqual(extracted);
});

test("a growing crop keeps every old pixel where Sharp extends the old composite", async () => {
  const { payload } = cases[1]!;
  const extended = await sharp(await composed(canvas), { raw: { width: canvas.width, height: canvas.height, channels: 4 } })
    .extend({ left: canvas.x - payload.x, top: canvas.y - payload.y, right: payload.x + payload.width - (canvas.x + canvas.width), bottom: payload.y + payload.height - (canvas.y + canvas.height), background: "#00000000" })
    .raw()
    .toBuffer();
  expect(await composed(payload)).toEqual(extended);
});
