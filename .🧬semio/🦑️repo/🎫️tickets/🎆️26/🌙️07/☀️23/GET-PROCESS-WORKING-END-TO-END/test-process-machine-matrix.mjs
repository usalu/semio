/** 🧰️ Checks the grouped browser machine laws against the contributed capability catalogues. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const readJson = (relative) => JSON.parse(readFileSync(new URL(relative, import.meta.url), "utf8"));
const cases = readJson("./process-actions-machines-all.json");
const expected = new Map([
  ["Generic Saw — Cut", "removes"],
  ["Generic Drill — Drill", "removes"],
  ["Generic Attacher — Attach", "adds to"],
]);
for (const extension of ["🪵️wood", "🔩️metal", "🧱️concrete", "🤖️robotic"]) {
  const descriptor = readJson(`../../../../../../../✏️s/🔌️plugins/🏭️process/🧩️extensions/${extension}/🧩️component/🔣️.json`);
  const catalogues = descriptor.manifest.topicContributions.filter(entry => entry.topic === "process.machines");
  assert.equal(catalogues.length, 1, extension);
  for (const machine of JSON.parse(catalogues[0].payload.machinesJson)) {
    for (const capability of machine.capabilities) {
      const label = `${machine.label} — ${capability.label}`;
      assert.ok(!expected.has(label), label);
      expected.set(label, machine.id === "screwGun" ? "keeps" : capability.recipe.recipe.endsWith("Attach") ? "adds to" : "removes");
    }
  }
}

const observed = new Set();
const volumeByDirection = { removes: 0.5, "adds to": 1.5, keeps: 1 };
for (const step of cases) {
  const named = /^([WTRCZ]\.\d{2})c (.+) adds one step and (removes from|adds to|keeps) the volume$/.exec(step.name);
  if (!named) continue;
  const [, id, label, directionName] = named;
  const direction = directionName === "removes from" ? "removes" : directionName;
  assert.equal(expected.get(label), direction, label);
  assert.ok(!observed.has(label), label);
  observed.add(label);
  const arm = cases.find(entry => entry.name.startsWith(`${id}a arm ${label} `));
  const commit = cases.find(entry => entry.name.startsWith(`${id}b click the workpiece`));
  assert.ok(arm && commit?.pointer, `${label} must arm the named capability and click the workpiece`);
  assert.ok(cases.indexOf(arm) < cases.indexOf(commit) && cases.indexOf(commit) < cases.indexOf(step), label);
  const before = { n: 0, vol: 1 };
  const expectedVolume = volumeByDirection[direction];
  async function observe(after) {
    globalThis.window = {
      __b: before,
      __h: {
        stepsNow: async predicate => { assert.ok(predicate(after), label); return after; },
        until: async predicate => assert.ok(predicate(), label),
        ok: assert.ok,
        json: JSON.stringify,
        notices: () => [],
      },
      __m: { util: () => "select" },
    };
    try {
      return JSON.parse(await Function(`return (${step.js})`)());
    } finally {
      delete globalThis.window;
    }
  }
  const evidence = await observe({ n: 1, vol: expectedVolume });
  assert.equal(`${evidence.machine} — ${evidence.cap}`, label);
  assert.equal(evidence.dVol, expectedVolume - 1);
  for (const after of [
    { n: 1, vol: direction === "keeps" ? 0.5 : 1 },
    { n: 1, vol: NaN },
    { n: 1, vol: expectedVolume, preview: "Preview failed" },
    { n: 0, vol: expectedVolume },
  ]) await assert.rejects(() => observe(after), undefined, label);
}
assert.deepEqual([...observed].sort(), [...expected.keys()].sort());
console.log(`Matched ${observed.size} authored machine placements to the catalogues and verified their volume assertions`);
