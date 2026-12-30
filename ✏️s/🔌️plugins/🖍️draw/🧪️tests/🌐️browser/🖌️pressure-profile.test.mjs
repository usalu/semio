import { test } from "node:test";
import assert from "node:assert/strict";
import Ajv from "ajv";
import schema from "./🖌️pressure-profile.schema.json" with { type: "json" };
import { createCanvas } from "@napi-rs/canvas";
import fixture from "./🖌️pressure-profile.json" with { type: "json" };
import { assertPressureProfilesV1 } from "./🖌️pressure-profile.mjs";

const image = (low, high) => {
  const canvas = createCanvas(200, 200), ctx = canvas.getContext("2d");
  ctx.fillStyle = "white"; ctx.fillRect(0, 0, 200, 200);
  ctx.fillStyle = "black";
  if (low) ctx.fillRect(60, 80 - low / 2, 80, low);
  if (high) ctx.fillRect(60, 120 - high / 2, 80, high);
  return ctx.getImageData(0, 0, 200, 200);
};
test("pressure profile requires a visibly wider second stroke", () => {
  assert.equal(new Ajv().validate(schema, fixture), true);
  assert(fixture.high > fixture.low);
  assertPressureProfilesV1(image(0, 0), image(4, 0), image(4, 12), fixture);
  assert.throws(() => assertPressureProfilesV1(image(0, 0), image(4, 0), image(4, 4), fixture), /wider/);
  assert.throws(() => assertPressureProfilesV1(image(0, 0), image(4, 0), image(4, 0), fixture), /stroke/);
  assert.throws(() => assertPressureProfilesV1(image(0, 0), image(12, 0), image(12, 4), fixture), /wider/);
});
