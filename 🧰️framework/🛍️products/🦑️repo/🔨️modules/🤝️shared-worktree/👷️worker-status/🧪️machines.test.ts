import {expect, test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {mkdirSync, mkdtempSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readMachinesV1} from "./🟨️machines.mjs";
import fixture from "./🧪️machines.json";
import schema from "./🧬️machines.json";

const validate = new Ajv2020({allErrors: true}).compile(schema);

const store = () => {
  const root = mkdtempSync(join(tmpdir(), "machines-"));
  for (const [origin, platform, host] of fixture.store.origins) {
    mkdirSync(join(root, "v1", "origins", origin), {recursive: true});
    if (host !== null) writeFileSync(join(root, "v1", "origins", origin, "ready.json"), JSON.stringify({host}));
    mkdirSync(join(root, "v1", "fleet", "mesh", "roster"), {recursive: true});
    if (platform !== null) writeFileSync(join(root, "v1", "fleet", "mesh", "roster", `${origin}.json`), JSON.stringify({originId: origin, platform}));
  }
  return {root, dispose: () => rmSync(root, {recursive: true, force: true})};
};

test("the overview joins outlet power, CPU, memory, disk and repo storage by origin, as the fixture expects", async () => {
  const space = store();
  try {
    const report = await readMachinesV1({storeRoot: space.root, observer: "g1-server", nowMs: fixture.nowMs, readers: {power: () => fixture.power, resources: async () => fixture.resources, storage: async () => fixture.storage}});
    expect(validate(report)).toBe(true);
    expect(report).toEqual(fixture.expected);
  } finally {space.dispose();}
});

test("a stalled or failing reader leaves its columns empty, marks the answer partial and keeps the budget", async () => {
  const space = store();
  try {
    const started = Date.now();
    const report = await readMachinesV1({storeRoot: space.root, observer: null, nowMs: fixture.nowMs, budgetMs: 200,
      readers: {power: () => {throw Error("no store");}, resources: () => new Promise(() => {}), storage: async () => fixture.storage}});
    expect(Date.now() - started).toBeLessThan(2000);
    expect(validate(report)).toBe(true);
    expect(report.partial).toBe(true);
    expect(report.outlets).toEqual([]);
    expect(report.machines.every(row => row.power === null && row.cpu === null && row.memory === null)).toBe(true);
    expect(report.machines.find(row => row.origin === "g1-m02")?.storage).toEqual(fixture.expected.machines.find(row => row.origin === "g1-m02")!.storage);
  } finally {space.dispose();}
});

test("a missing store yields a valid, empty, partial overview", async () => {
  const report = await readMachinesV1({storeRoot: join(tmpdir(), "no-such-store-for-machines"), nowMs: fixture.nowMs, budgetMs: 300,
    readers: {power: () => ({outlets: [], machines: {}}), resources: async () => ({machines: {}, partial: true}), storage: async () => ({machines: {}})}});
  expect(validate(report)).toBe(true);
  expect(report).toMatchObject({machines: [], outlets: [], partial: true});
});
