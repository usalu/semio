import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { civilInstant, houseSun } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌍️climate/☀️solar/🟦️.ts";
import { getHouseSite } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import fixture from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🌳️house-context/🔣️.json";

const { DateTime } = createRequire(import.meta.url)("luxon") as {
  DateTime: {
    fromObject(value: { year: number; month: number; day: number; hour: number }, options: { zone: string }): {
      getPossibleOffsets(): readonly { toMillis(): number }[];
    };
  };
};
for (const [id] of fixture.sites) {
  const site = getHouseSite(id);
  assert.ok(site, id);
  const local = { year: 2028, month: 10, day: 29 };
  const expected = [0, 1, 2, 3].map((hour) => ({
    hour,
    instants: DateTime.fromObject({ ...local, hour }, { zone: site.timeZone }).getPossibleOffsets().map((entry) => entry.toMillis()).sort((a, b) => a - b),
  })).filter((candidate) => candidate.instants.length > 1);
  assert.equal(expected.length, 1, site.timeZone);
  const { hour, instants } = expected[0]!;
  const civil = { ...local, hour, minute: 0 };
  assert.deepEqual([
    civilInstant(civil, site.timeZone)?.getTime(),
    civilInstant({ ...civil, occurrence: "later" }, site.timeZone)?.getTime(),
  ], instants, id);
  const earlySun = houseSun(site, civil);
  const lateSun = houseSun(site, { ...civil, occurrence: "later" });
  assert.ok(earlySun && lateSun && earlySun.azimuth !== lateSun.azimuth, id);
  console.log(id, site.timeZone, hour, ...instants.map((ms) => new Date(ms).toISOString()));
}
