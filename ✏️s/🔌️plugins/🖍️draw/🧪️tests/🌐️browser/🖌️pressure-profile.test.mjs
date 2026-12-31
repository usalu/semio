import { test } from "node:test";
import assert from "node:assert/strict";
import Ajv from "ajv";
import schema from "./🖌️pressure-profile.schema.json" with { type: "json" };
import { createCanvas } from "@napi-rs/canvas";
import fixture from "./🖌️pressure-profile.json" with { type: "json" };
import { assertPressureProfilesV1 } from "./🖌️pressure-profile.mjs";
import persistence from "./🖌️pressure-persistence.json" with { type: "json" };
import { verifyPressurePersistenceV1 } from "./🖌️pressure-journey.mjs";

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

for (const row of persistence.cases) test(`pressure save and reload: ${row.name}`, async () => {
  const original = JSON.stringify({layers:persistence.layers});
  const restored = persistence.layers.filter(layer => layer.id !== row.remove)
    .map(layer => layer.id === row.move ? { ...layer, transform: { ...layer.transform, y: 1 } } : layer);
  const events = [];
  let readCount = 0;
  const draw = {
    page: {
      async evaluate() { events.push("settle"); },
      locator(key) {
        assert.match(key, /semio-save-state="saved"/);
        return { first: () => ({ async waitFor() { events.push("saved"); } }) };
      },
    },
    async saved() { events.push("export"); return readCount++ ? JSON.stringify({layers:restored}) : original; },
    async counts(count) { events.push(`layers:${count}`); },
  };
  const verify = verifyPressurePersistenceV1(draw, async () => { events.push("reload"); });
  if (row.expectedPass) assert.equal(await verify, persistence.layers.length);
  else await assert.rejects(verify, /restored pressure strokes/);
  assert.deepEqual(events, ["export", "settle", "saved", "reload", "layers:3", "saved", "export"]);
});
