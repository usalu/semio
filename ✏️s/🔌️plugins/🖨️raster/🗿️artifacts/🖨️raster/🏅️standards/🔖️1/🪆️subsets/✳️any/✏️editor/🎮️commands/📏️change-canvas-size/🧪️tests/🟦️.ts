/** 🧪️ The neutral anchor rows against where Sharp's extend and extract keep a marked pixel, and the command schemas. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import sharp from "sharp";

import crop from "../../✂️crop-canvas/🧬️schema/🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const gravity = { topLeft: "northwest", top: "north", topRight: "northeast", left: "west", center: "centre", right: "east", bottomLeft: "southwest", bottom: "south", bottomRight: "southeast" } as const;

test("the command schemas admit their payloads and refuse an unknown anchor", () => {
  const ajv = new Ajv({ strict: false });
  const validate = ajv.compile(schema);
  for (const row of fixture.cases) expect(validate(row.payload)).toBe(true);
  expect(validate({ width: 8, height: 8, anchor: "middle", constrain: false })).toBe(false);
  expect(new Ajv({ strict: false }).compile(crop)({ x: -1.5, y: 2, width: 3, height: 4 })).toBe(true);
});

test("the anchored content stays where Sharp's gravity keeps it", async () => {
  const old = fixture.canvas;
  for (const { payload, expected } of fixture.cases) {
    if (expected.width < old.width || expected.height < old.height) continue;
    const position = gravity[payload.anchor as keyof typeof gravity];
    const marked = await sharp({ create: { width: old.width, height: old.height, channels: 3, background: "#ffffff" } }).png().toBuffer();
    const { data, info } = await sharp({ create: { width: expected.width, height: expected.height, channels: 3, background: "#000000" } })
      .composite([{ input: marked, gravity: position }])
      .raw()
      .toBuffer({ resolveWithObject: true });
    const first = Array.from({ length: info.width * info.height }, (_, at) => at).find(at => data[at * info.channels] === 255)!;
    expect(Math.abs((first % info.width) - (old.x - expected.x))).toBeLessThanOrEqual(1);
    expect(Math.abs(Math.floor(first / info.width) - (old.y - expected.y))).toBeLessThanOrEqual(1);
  }
});
