/** 🔮️ Oracle on the React host's own residency rule: a generation without a delta leaves the instance lane authoritative. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { advanceWorldInstanceResidency } from "../../../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔗️instance-selection/🟦️.ts";

const law = JSON.parse(readFileSync(new URL("../🧫️fixtures/🚚️lanes.json", import.meta.url), "utf8"));
const lane = (records: readonly unknown[]): string => JSON.stringify(records);

describe("wfc3d preview lanes", () => {
  test("takes every record from the instance lane when no delta is sent, then applies the chained delta", () => {
    const [first, chained] = law.cases;
    expect([first.delta, chained.delta]).toEqual([false, true]);
    const moved = { ...law.records[0], position: [0, 1, 0] };
    const full = advanceWorldInstanceResidency(null, lane(law.records), null);
    expect(full.records.map((record) => record.id)).toEqual(["a", "b"]);
    const seeded = { revision: chained.base, records: full.records };
    const delta = JSON.stringify({ base: chained.base, revision: chained.revision, count: 2, changed: [moved], removed: [] });
    const next = advanceWorldInstanceResidency(seeded, lane([moved, law.records[1]]), delta);
    expect(next.revision).toBe(chained.revision);
    expect(next.records[0].position).toEqual([0, 1, 0]);
    const unchained = advanceWorldInstanceResidency(full, lane([moved, law.records[1]]), delta);
    expect(unchained.records[0].position).toEqual([0, 1, 0]);
  });
});
