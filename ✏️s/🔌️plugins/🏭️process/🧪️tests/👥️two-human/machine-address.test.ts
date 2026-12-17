import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

test("machine address cases conform to the language-neutral schema", () => {
  const root = new URL("../../🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/", import.meta.url);
  const schema = JSON.parse(readFileSync(new URL("🔬️machine-address.schema.json", root), "utf8"));
  const cases = JSON.parse(readFileSync(new URL("machine-address.json", root), "utf8"));
  expect(new Ajv().validate(schema, cases)).toBe(true);
});

test("demo machine origins name their real catalog machines", () => {
  const root = new URL("../../🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/", import.meta.url);
  for (const [file, catalog, count] of [["🎬️demo/🗣️.dsl.semio", "wood", 8], ["🌲️concrete-forest/🗣️.dsl.semio", "concrete", 7]] as const) {
    const source = readFileSync(new URL(file, root), "utf8");
    expect(source).not.toContain("Generic Saw");
    expect(source).not.toContain("Generic Drill");
    expect(source).not.toContain("Generic Attacher");
    const records = [...source.matchAll(new RegExp(String.raw`\{ id=([^ ]+) catalog-id=` + catalog + String.raw`\b`, "g"))];
    expect(records.length).toBe(count);
    for (const origin of source.matchAll(/origin=machine-id=([^ ]+) capability-id=([^\s]+)/g)) {
      const index = records.findIndex(record => record[1] === origin[1]);
      expect(index).toBeGreaterThanOrEqual(0);
      const machine = source.slice(records[index]!.index, records[index + 1]?.index ?? source.indexOf("origin=machine-id="));
      expect(machine).toContain(`{ id=${origin[2]} `);
    }
  }
});

test("wet-curing transition cases conform to the shared schema", () => {
  const root = new URL("../../🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/", import.meta.url);
  const schema = JSON.parse(readFileSync(new URL("wet-cure.schema.json", root), "utf8"));
  const fixture = JSON.parse(readFileSync(new URL("wet-cure.json", root), "utf8"));
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) {
    expect(row.expectedVolume).toBe(row.stockVolume);
    expect(row.coverageAccepted).toBe(row.blanketWidth >= row.stockWidth && row.blanketDepth >= row.stockDepth);
    expect(row.expectedMoistCuringSeconds).toBe(row.enabled && row.coverageAccepted ? row.durationSeconds : 0);
  }
  for (const cursor of fixture.timeline.cursors) {
    const seconds = fixture.timeline.steps.filter((step: {index: number}) => step.index < cursor.index).reduce((total: number, step: {enabled: boolean, durationSeconds: number}) => total + (step.enabled ? step.durationSeconds : 0), 0);
    expect(seconds).toBe(cursor.expectedMoistCuringSeconds);
  }
});
