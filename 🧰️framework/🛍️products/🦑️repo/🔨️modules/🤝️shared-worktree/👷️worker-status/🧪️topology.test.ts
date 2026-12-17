import {expect, test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {mkdir, mkdtemp, readFile, rm, writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {basename, join} from "node:path";
import {projectTopologyV1, readTopologyV1} from "./🟨️topology.mjs";
import schema from "./🧬️topology.json";
import fixture from "./🧪️topology.json";

test("topology keeps declared groups and timestamped worker facts distinct", () => {
  const validate = new Ajv2020().compile(schema);
  const report = projectTopologyV1(fixture);
  expect(validate(report)).toBe(true);
  expect(report.groups[0].peerGroups).toEqual(["g2", "g3"]);
  expect(report.workers.map(row => row.id)).toEqual(fixture.expectedWorkerOrder);
  expect(report.workers[0]).toMatchObject({platform: null, reach: null, sshPort: null, replicaSync: null, workerAtMs: null});
  expect(report.workers[1]).toMatchObject({addresses: fixture.expectedAddresses, sshPort: 22977,
    workerState: "backoff", workerStage: "native", workerAtMs: 2400, replicaAtMs: 2500, addressObservedAtMs: 2300});
  expect(report.workers[1].interfaces).toEqual([{name: "Ethernet", address: "192.0.2.1", family: 4, prefix: 24, scope: "private"}]);
  const unavailable = projectTopologyV1({...fixture, storeAvailable: false, workers: []});
  expect(validate(unavailable)).toBe(true);
  expect(unavailable.groups).toEqual(report.groups);
  expect(unavailable.workers).toHaveLength(0);
});

test("a stalled network read returns declared groups and available worker facts", async () => {
  const root = await mkdtemp(join(tmpdir(), "topology-"));
  const state = join(root, ".cache", "f");
  const directory = join(root, "v1", "origins", "g1-test");
  try {
    await mkdir(state, {recursive: true});
    await mkdir(directory, {recursive: true});
    await writeFile(join(state, "machine.json"), JSON.stringify({originId: "g1-test", groupId: "g1", storeRoot: root}));
    await writeFile(join(directory, "ready.json"), JSON.stringify({state: "running", updatedMs: 2000}));
    const report = await readTopologyV1(root, 3000, {
      budgetMs: 400,
      readText: (path, options) => basename(String(path)) === "addresses.json" ? new Promise<string>(() => {}) : readFile(path, options),
    });
    expect(new Ajv2020().compile(schema)(report)).toBe(true);
    expect(report).toMatchObject({storeAvailable: true, partial: true, group: "g1"});
    expect(report.groups.length).toBeGreaterThan(0);
    expect(report.workers).toEqual([expect.objectContaining({id: "g1-test", workerState: "running", addresses: []})]);
  } finally {
    await rm(root, {force: true, recursive: true});
  }
});
