import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { assessOutlet } from "../🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("./🧫️cases.json", import.meta.url), "utf8"));

for (const row of fixture.cases) {
  test(row.name, () => {
    const watts = new Map<number, number>(fixture.watts.map((value: number, minute: number) => [minute, row.watts ?? value]));
    const cpus = new Map<string, Map<number, number>>();
    for (const [worker, source] of Object.entries(row.workers)) {
      const values = typeof source === "number" ? fixture.watts.map(() => source) : fixture[String(source)];
      cpus.set(worker, new Map(values.slice(0, row.truncate).map((value: number, minute: number) => [minute + (row.offset ?? 0), value])));
    }
    const result = assessOutlet(watts, cpus);
    assert.equal(result.status, row.status);
    assert.equal(result.candidates[0]?.worker, row.first);
    if (row.score !== undefined) assert.ok(Math.abs((result.candidates[0]?.correlation ?? NaN) - row.score) < 1e-10);
  });
}
