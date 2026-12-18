import {expect, test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readMachinesV1} from "./🟨️machines.mjs";
import fixture from "./🧪️machines.json";
import schema from "./🧬️machines.json";
import fleet from "./🔣️fleet.json";
import fleetSchema from "./🧬️fleet.json";

const validate = new Ajv2020({allErrors: true}).compile(schema);

const store = () => {
  const root = mkdtempSync(join(tmpdir(), "machines-"));
  for (const [origin, platform, host, addresses] of fixture.store.origins as unknown as [string, string | null, string | null, string[]][]) {
    mkdirSync(join(root, "v1", "origins", origin), {recursive: true});
    if (host !== null) writeFileSync(join(root, "v1", "origins", origin, "ready.json"), JSON.stringify({host}));
    mkdirSync(join(root, "v1", "fleet", "mesh", "roster"), {recursive: true});
    if (platform !== null) writeFileSync(join(root, "v1", "fleet", "mesh", "roster", `${origin}.json`), JSON.stringify({originId: origin, platform, addresses}));
  }
  return {root, dispose: () => rmSync(root, {recursive: true, force: true})};
};

test("the overview joins outlet power, CPU, memory, disk and repo storage by origin, as the fixture expects", async () => {
  const space = store();
  try {
    const report = await readMachinesV1({storeRoot: space.root, observer: "g1-server", nowMs: fixture.nowMs, registry: fixture.registry as any, bindings: fixture.bindings, readers: {power: () => fixture.power, resources: async () => fixture.resources, storage: async () => fixture.storage, identity: async () => fixture.identities}});
    expect(validate(report)).toBe(true);
    expect(report as unknown).toEqual(fixture.expected);
  } finally {space.dispose();}
});

test("a stalled or failing reader leaves its columns empty, marks the answer partial and keeps the budget", async () => {
  const space = store();
  try {
    const started = Date.now();
    const report = await readMachinesV1({storeRoot: space.root, observer: null, nowMs: fixture.nowMs, budgetMs: 200, registry: fixture.registry as any, bindings: fixture.bindings,
      readers: {power: () => {throw Error("no store");}, resources: () => new Promise(() => {}), storage: async () => fixture.storage, identity: async () => ({})}});
    expect(Date.now() - started).toBeLessThan(2000);
    expect(validate(report)).toBe(true);
    expect(report.partial).toBe(true);
    expect(report.outlets).toEqual([]);
    expect(report.machines.every(row => row.power === null && row.cpu === null && row.memory === null)).toBe(true);
    expect(report.machines.find(row => row.origin === "g1-m02")?.storage).toEqual(fixture.expected.machines.find(row => row.origin === "g1-m02")!.storage);
  } finally {space.dispose();}
});

test("a missing store yields a valid, empty, partial overview", async () => {
  const report = await readMachinesV1({storeRoot: join(tmpdir(), "no-such-store-for-machines"), nowMs: fixture.nowMs, budgetMs: 300, registry: {version: 1, machines: {}}, bindings: {},
    readers: {power: () => ({outlets: [], machines: {}}), resources: async () => ({machines: {}, partial: true}), storage: async () => ({machines: {}}), identity: async () => ({})}});
  expect(validate(report)).toBe(true);
  expect(report).toMatchObject({machines: [], outlets: [], partial: true});
});

const issues = (origin: string) => fixture.expected.machines.find(row => row.origin === origin)!.issues;

test("the fixture expects each consistency issue with typed keys, en/de texts and the exact fix", () => {
  expect(issues("g1-server").map(issue => issue.key)).toEqual(["host-name-mismatch", "outlet-name-mismatch"]);
  expect(issues("g1-server")[0]!.fix).toBe("sudo scutil --set ComputerName semio-g1-server && sudo scutil --set LocalHostName semio-g1-server && sudo scutil --set HostName semio-g1-server");
  expect(issues("g1-server")[1]!.fix).toContain("\"method\":\"Switch.SetConfig\"");
  expect(issues("g1-m02").map(issue => issue.key)).toEqual(["identity-missing", "host-name-mismatch", "duplicate-host-name"]);
  expect(issues("g1-m05").map(issue => issue.key)).toEqual(["identity-stale", "host-name-mismatch", "outlet-unverified", "ip-mismatch", "rustdesk-missing"]);
  expect(issues("g1-m05")[1]!.fix).toBe("Rename-Computer -NewName semio-g1-m05 -Force");
  expect(issues("g1-m05").find(issue => issue.key === "outlet-unverified")!.fix).toBeNull();
  for (const row of fixture.expected.machines) for (const issue of row.issues) {
    expect(issue.en.length).toBeGreaterThan(0);
    expect(issue.de.length).toBeGreaterThan(0);
    expect(issue.en).not.toBe(issue.de);
    expect(`${issue.en}${issue.de}`).not.toMatch(/[{}]/u);
  }
});

test("a machine whose names, outlet, address and RustDesk are consistent has no issue", async () => {
  const space = store();
  try {
    const identity = {...fixture.identities["g1-server"], names: {computer: "semio-g1-server", local: "semio-g1-server", host: null}, atMs: fixture.nowMs};
    const outlets = fixture.power.outlets.map(row => row.origin === "g1-server" ? {...row, label: "semio-g1-server"} : row);
    const machines = {...fixture.power.machines, "g1-server": {...fixture.power.machines["g1-server"], label: "semio-g1-server"}};
    const report = await readMachinesV1({storeRoot: space.root, nowMs: fixture.nowMs, registry: fixture.registry as any, bindings: fixture.bindings,
      readers: {power: () => ({outlets, machines}), resources: async () => fixture.resources, storage: async () => fixture.storage, identity: async () => ({"g1-server": identity})}});
    expect(validate(report)).toBe(true);
    expect(report.machines.find(row => row.origin === "g1-server")!.issues).toEqual([]);
  } finally {space.dispose();}
});

test("the declared registry matches its schema, names every origin semio-<origin>, references existing outlet bindings and keeps addresses unique", () => {
  const validateFleet = new Ajv2020({allErrors: true}).compile(fleetSchema);
  expect(validateFleet(fleet)).toBe(true);
  const plugs = JSON.parse(readFileSync(join(import.meta.dir, "🔌️power", "🔣️plugs.json"), "utf8")).plugs;
  const addresses: string[] = [];
  for (const [origin, row] of Object.entries(fleet.machines)) {
    expect(row.name).toBe(`semio-${origin}`);
    if (row.plug !== null) expect(plugs[row.plug.split("/").pop()!]).toBeDefined();
    if (row.ipv4 !== null) addresses.push(row.ipv4);
  }
  for (const origin of Object.keys(plugs)) expect(fleet.machines[origin as keyof typeof fleet.machines]?.plug).toBe(`🔌️power/🔣️plugs.json#/plugs/${origin}`);
  expect(new Set(addresses).size).toBe(addresses.length);
});
