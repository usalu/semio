/** 🧪️ The nudge rows against the command schema and against where Sharp composites the moved layer. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import sharp from "sharp";

import schema from "../🧬️schema/🔣️.json";
import { moveLayer } from "../🟦️";
import fixture from "./🧫️fixtures/🔣️.json";

const { canvas, source, layer, cases } = fixture;

async function marked(x: number, y: number): Promise<number[]> {
  const { data, info } = await sharp({ create: { width: canvas.width, height: canvas.height, channels: 3, background: "#000000" } })
    .composite([{ input: { create: { width: source.width, height: source.height, channels: 3, background: "#ffffff" } }, left: x - source.width / 2 - canvas.x, top: y - source.height / 2 - canvas.y }])
    .raw()
    .toBuffer({ resolveWithObject: true });
  return Array.from({ length: info.width * info.height }, (_, at) => at).filter((at) => data[at * info.channels] === 255);
}

test("every row moves, stays or is refused as recorded", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  for (const { name, payload, locked, expected } of cases) {
    expect(validate(payload), name).toBe(true);
    const change = moveLayer(payload, { ...layer, locked });
    if (typeof expected === "object" && expected) expect(change, name).toEqual({ layerId: layer.id, expected: layer.transform, transform: { ...layer.transform, ...expected } });
    else expect(change, name).toBe(expected as null);
  }
});

test("a nudged layer covers Sharp's composite shifted by the step", async () => {
  const [{ payload }] = cases as [(typeof cases)[number]];
  const change = moveLayer(payload, layer);
  if (!change || typeof change === "string") throw new Error("the first row moves");
  const before = await marked(change.expected.x, change.expected.y);
  expect(await marked(change.transform.x, change.transform.y)).toEqual(before.map((at) => at + payload.dx + payload.dy * canvas.width));
});
