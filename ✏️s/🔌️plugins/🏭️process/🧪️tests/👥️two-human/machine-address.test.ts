import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import catalog from "../../🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🪚️machines-and-catalogs/🧰️generic-catalog/🔣️.json";

test("machine address cases conform to the language-neutral schema", () => {
  const root = new URL("../../🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/", import.meta.url);
  const schema = JSON.parse(readFileSync(new URL("🔬️machine-address.schema.json", root), "utf8"));
  const cases = JSON.parse(readFileSync(new URL("machine-address.json", root), "utf8"));
  expect(new Ajv().validate(schema, cases)).toBe(true);
});

test("shipped scenes link each step to an embedded capability and its input piece", () => {
  const root = new URL("../../🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/", import.meta.url);
  for (const [file, count] of [
    ["🖼️assets/🎬️demo/🗣️.dsl.semio", 4],
    ["🚪️io/📝️text/📸️snapshot/🦀️.rs", 4],
    ["🖼️assets/🌲️concrete-forest/🗣️.dsl.semio", 7],
  ] as const) {
    const source = readFileSync(new URL(file, root), "utf8");
    const machines = new Map([...source.matchAll(/\{ id=(\S+) icon-id=\S+ label=.*? capabilities=\[([\s\S]*?) \] \}/g)].map(match => [match[1], match[2]]));
    expect([...machines.keys()]).toEqual(catalog.machines.map(machine => machine.id));
    const steps = [...source.matchAll(/\{ id=(\S+) label=(?:"[^"]+"|\S+) input=("[^"]+"|\S+) enabled=true origin=machine-id=(\S+) capability-id=(\S+)/g)];
    expect(steps).toHaveLength(count);
    let input = /stock-id=(\S+)/.exec(source)![1];
    for (const [, id, target, machineId, capabilityId] of steps) {
      expect(target!.replaceAll('"', "")).toBe(input);
      input = `${id}#0`;
      expect(catalog.machines.find(machine => machine.id === machineId)?.capabilities.some(capability => capability.id === capabilityId)).toBe(true);
      expect(machines.get(machineId)).toContain(`{ id=${capabilityId} `);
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

test("shared acceptance cuts use the seeded tool and fit the timber starter", () => {
  const contract = JSON.parse(readFileSync(new URL("./cut-contract.json", import.meta.url), "utf8"));
  const machine = catalog.machines.find(row => row.id === contract.machineId);
  const capability = machine?.capabilities.find(row => row.id === contract.capabilityId);
  expect(capability?.recipe.recipe).toBe("bladeCut");
  const value = (name: string) => capability!.parameters.find(row => row.id === name)!.value;
  expect(value("length")).toBeGreaterThan(contract.stock.depth);
  expect(value("depth")).toBeGreaterThan(contract.stock.height);
  expect(contract.stock.width / 2 - 0.09).toBeGreaterThan(value("kerf"));
  expect(contract.cutZ).toBe(contract.stock.height / 2);
  const stockCommand = readFileSync(new URL("../../🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🪵️stock/🦀️.rs", import.meta.url), "utf8");
  expect(stockCommand).toContain(`width: ${contract.stock.width}, depth: ${contract.stock.depth}, height: ${contract.stock.height}`);
  for (const file of ["process-two-peer-edit.ts", "process-two-peer-cross-undo.ts"]) {
    const source = readFileSync(new URL(file, import.meta.url), "utf8");
    expect(source).toContain("freshTimber");
    expect(source).toContain("stageCut");
  }
});
