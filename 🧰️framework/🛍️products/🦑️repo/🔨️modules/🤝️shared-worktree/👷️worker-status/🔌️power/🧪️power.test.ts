import {expect, test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {mkdirSync, mkdtempSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readFleetPowerV1, readPlugBindingsV1} from "./🟨️.mjs";
import fixture from "./🧪️power.json";
import plugsSchema from "./🧬️plugs.json";
import powerSchema from "./🧬️power.json";

const ajv = new Ajv2020({allErrors: true});
const validatePower = ajv.compile(powerSchema);
const validatePlugs = ajv.compile(plugsSchema);

const store = (files: Record<string, unknown>, plugs?: unknown) => {
  const root = mkdtempSync(join(tmpdir(), "fleet-power-"));
  const directory = join(root, "v1", "fleet", "power");
  mkdirSync(directory, {recursive: true});
  for (const [name, value] of Object.entries(files)) writeFileSync(join(directory, name), JSON.stringify(value));
  writeFileSync(join(directory, "._g1-junk.json"), "binary garbage");
  writeFileSync(join(root, "plugs.json"), JSON.stringify(plugs ?? {version: 1, plugs: {}}));
  return {root, plugs: join(root, "plugs.json"), dispose: () => rmSync(root, {recursive: true, force: true})};
};

test("the fixture store projects to the language-agnostic expectation and validates against the schema", () => {
  const space = store(fixture.files, fixture.plugs);
  try {
    const result = readFleetPowerV1({storeRoot: space.root, nowMs: fixture.nowMs, staleMs: fixture.staleMs, plugs: space.plugs});
    expect(result).toEqual(fixture.expected);
    expect(validatePower(result)).toBe(true);
    expect(validatePower(fixture.expected)).toBe(true);
  } finally {space.dispose();}
});

test("an independent reference picks the freshest reading per outlet", () => {
  const space = store(fixture.files, fixture.plugs);
  try {
    const result = readFleetPowerV1({storeRoot: space.root, nowMs: fixture.nowMs, plugs: space.plugs});
    const reference = new Map<string, {watts: number; at: number}>();
    for (const [name, file] of Object.entries(fixture.files)) {
      if (!name.endsWith(".json") || name === "inventory.json") continue;
      for (const [key, row] of Object.entries((file as any).outlets as Record<string, {watts: number; at: number}>)) if (!reference.has(key) || reference.get(key)!.at < row.at) reference.set(key, row);
    }
    expect(result.outlets.length).toBe(reference.size);
    for (const outlet of result.outlets) expect(reference.get(`${outlet.device}.${outlet.channel}`)).toMatchObject({watts: outlet.watts, at: outlet.atMs});
  } finally {space.dispose();}
});

test("a declared binding wins over calibration and a calibration claimed by two outlets is ignored", () => {
  const rows = (worker: string) => ({status: "candidate", sampledMinutes: 120, candidates: [{worker, correlation: 0.9, pairedMinutes: 100}]});
  const space = store({
    ...fixture.files,
    "g1-server.calibration": {advisory: true, observer: "g1-server", fromMs: 0, toMs: 990000, workerCount: 2, outlets: [
      {outlet: "shellypstripg4-d885acec7c04.0", ...rows("g1-m11")}, {outlet: "shellypstripg4-d885acec7c04.1", ...rows("g1-m11")}, {outlet: "shellyplugmg3-083af2d66674.0", ...rows("g1-m11")}]},
  }, fixture.plugs);
  try {
    const result = readFleetPowerV1({storeRoot: space.root, nowMs: fixture.nowMs, plugs: space.plugs});
    expect(Object.keys(result.machines)).toEqual(["g1-server"]);
    expect(result.machines["g1-server"].source).toBe("binding");
  } finally {space.dispose();}
});

test("binding evidence validates in the schema and the reader, and both reject the same malformed evidence", () => {
  const plug = {device: "shellyplugmg3-083af2d66674", switch: 0, label: "srv"};
  const file = (evidence: unknown) => ({version: 1, plugs: {"g1-m01": {...plug, evidence}}});
  const space = store({}, file({method: "pulse", atMs: 1, deltaWatts: 12.5, secondDeltaWatts: 1.5}));
  try {
    expect(readPlugBindingsV1(space.plugs).plugs["g1-m01"].evidence).toEqual({method: "pulse", atMs: 1, deltaWatts: 12.5, secondDeltaWatts: 1.5});
    for (const [evidence, valid] of [[{method: "declared", atMs: 0}, true], [{method: "correlation", atMs: 2, r: 0.93, secondR: 0.41, samples: 300}, true], [{method: "correlation", atMs: 2, r: "x"}, false], [{method: "correlation", atMs: 2, samples: 1.5}, false], [undefined, true], [{method: "guess", atMs: 1}, false], [{method: "pulse"}, false], [{method: "pulse", atMs: 1, deltaWatts: "9"}, false], [{method: "pulse", atMs: 1, extra: 1}, false]] as const) {
      const value = file(evidence);
      expect(validatePlugs(value)).toBe(valid);
      writeFileSync(space.plugs, JSON.stringify(value));
      if (valid) expect(readPlugBindingsV1(space.plugs)).toEqual(value); else expect(() => readPlugBindingsV1(space.plugs)).toThrow("invalid plug binding");
    }
  } finally {space.dispose();}
});

test("a missing store yields an empty valid projection", () => {
  const space = store({}, undefined);
  try {
    const result = readFleetPowerV1({storeRoot: join(space.root, "absent"), nowMs: 5, plugs: space.plugs});
    expect(result).toEqual({version: 1, observedAtMs: 5, observers: [], outlets: [], machines: {}});
    expect(validatePower(result)).toBe(true);
  } finally {space.dispose();}
});

test("the declared bindings validate against their schema and by the hand check", () => {
  const bindings = readPlugBindingsV1();
  expect(validatePlugs(bindings)).toBe(true);
  expect(Object.keys(bindings.plugs)).toEqual(expect.arrayContaining(["g1-m01", "g1-m04", "g1-m05", "g1-server"]));
  expect(Object.entries(bindings.plugs).filter(([origin]) => !["g1-m01", "g1-m04", "g1-m05", "g1-server"].includes(origin)).every(([, binding]) => (binding as {evidence?: {method?: string}}).evidence?.method !== undefined)).toBe(true);
  const space = store({}, {version: 1, plugs: {"g1-m01": {device: "bad", switch: 0, label: "x"}}});
  try {
    expect(validatePlugs({version: 1, plugs: {"g1-m01": {device: "bad", switch: 0, label: "x"}}})).toBe(false);
    expect(() => readPlugBindingsV1(space.plugs)).toThrow();
  } finally {space.dispose();}
});
