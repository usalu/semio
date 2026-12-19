import {expect, test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, truncateSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {decodeRingHeaderV1, projectMachineV1, readFleetResourcesV1, readRingTailV1, sampleLocalResourcesV1} from "./🟨️.mjs";
import fixture from "./🧪️resources.json";
import schema from "./🧬️resources.json";

const ajv = new Ajv2020({allErrors: true, allowUnionTypes: true}).addSchema(schema, "resources");
const validate = ajv.getSchema("resources")!;
const validateMachine = ajv.getSchema("resources#/$defs/machine")!;
const LIVE = process.env.SEMIO_WORKER_STATUS_TEST_STORE ?? "/Users/Shared/semio-store";
type Ring = {stepMs: number; slots: number; samples: {atMs: number; series: Record<string, number[]>}[]};

const writeRing = (file: string, ring: Ring, names: readonly string[]) => {
  const text = Buffer.from(names.join("\n"), "utf8"), slotBytes = 8 + names.length * 36 + 8, dataOffset = Math.ceil((64 + text.length) / 8) * 8;
  const buffer = Buffer.alloc(dataOffset + ring.slots * slotBytes);
  buffer.write("SMRG", 0, "latin1");
  buffer.writeUInt32LE(1, 4); buffer.writeUInt32LE(ring.stepMs, 8); buffer.writeUInt32LE(ring.slots, 12); buffer.writeUInt32LE(names.length, 16);
  buffer.writeUInt32LE(text.length, 20); buffer.writeUInt32LE(slotBytes, 24); buffer.writeUInt32LE(dataOffset, 28);
  buffer.writeBigUInt64LE(BigInt(Math.max(...ring.samples.map(sample => sample.atMs))), 40); buffer.writeBigUInt64LE(1n, 48);
  text.copy(buffer, 64);
  for (const sample of ring.samples) {
    const at = dataOffset + (Math.floor(sample.atMs / ring.stepMs) % ring.slots) * slotBytes;
    buffer.writeBigUInt64LE(BigInt(sample.atMs), at);
    for (const [name, [count, min, max, sum, last]] of Object.entries(sample.series)) {
      const base = at + 8 + names.indexOf(name) * 36;
      buffer.writeUInt32LE(count, base); [min, max, sum, last].forEach((value, index) => buffer.writeDoubleLE(value, base + 4 + index * 8));
    }
  }
  writeFileSync(file, buffer);
};

const buildStore = () => {
  const root = mkdtempSync(join(tmpdir(), "fleet-resources-"));
  for (const [origin, spec] of Object.entries(fixture.origins)) {
    const directory = join(root, "v1", "origins", origin);
    mkdirSync(join(directory, "metrics"), {recursive: true});
    if (spec.memory !== null) writeFileSync(join(directory, "memory.json"), typeof spec.memory === "string" ? spec.memory : JSON.stringify(spec.memory));
    for (const [tier, ring] of Object.entries(spec.rings)) writeRing(join(directory, "metrics", `${tier}.ring`), ring as Ring, fixture.seriesNames);
  }
  return root;
};

test("the fixture store projects to the expected machines and omits the origin without files", async () => {
  const root = buildStore();
  try {
    const result = await readFleetResourcesV1({storeRoot: root, nowMs: fixture.nowMs, staleMs: fixture.staleMs});
    expect(result.machines).toEqual(fixture.expected.machines);
    expect(Object.keys(result.machines)).not.toContain(fixture.expected.omitted[0]);
    expect(result.partial).toBe(false);
    expect(result.observedAtMs).toBe(fixture.nowMs);
  } finally {rmSync(root, {force: true, recursive: true});}
});

test("every output validates against the schema, as the third-party Ajv2020 oracle sees it", async () => {
  const root = buildStore();
  try {
    const result = await readFleetResourcesV1({storeRoot: root, nowMs: fixture.nowMs});
    expect(validate(result)).toBe(true);
    expect(validate({...result, version: 2})).toBe(false);
    expect(validateMachine({...result.machines["g1-fresh"], cpu: {busy: 1.5, load: 0, cores: 1}})).toBe(false);
    expect(validate(await readFleetResourcesV1({storeRoot: join(root, "absent"), nowMs: fixture.nowMs}))).toBe(true);
  } finally {rmSync(root, {force: true, recursive: true});}
});

test("missing, truncated and garbage files give nulls and never throw", async () => {
  const root = buildStore();
  try {
    const ring = join(root, "v1", "origins", "g1-corrupt", "metrics", "t0.ring");
    truncateSync(ring, 100);
    const origin = join(root, "v1", "origins", "g1-garbage", "metrics");
    mkdirSync(origin, {recursive: true});
    writeFileSync(join(origin, "t0.ring"), Buffer.alloc(5000, 7));
    writeFileSync(join(root, "v1", "origins", "g1-garbage", "memory.json"), JSON.stringify({version: 1, atMs: fixture.nowMs, host: {totalMegabytes: -4}}));
    const result = await readFleetResourcesV1({storeRoot: root, nowMs: fixture.nowMs});
    expect(result.machines["g1-corrupt"]!.cpu).toEqual({busy: null, load: null, cores: null});
    expect(result.machines["g1-corrupt"]!.memory.totalBytes).toBeNull();
    expect(result.machines["g1-garbage"]!.memory.totalBytes).toBeNull();
    expect(result.machines["g1-garbage"]!.cpu).toEqual({busy: null, load: null, cores: null});
    expect(validate(result)).toBe(true);
    expect((await readRingTailV1(join(root, "absent.ring"))).size).toBe(0);
    expect(await readFleetResourcesV1({storeRoot: "\0"})).toMatchObject({machines: {}, partial: false});
  } finally {rmSync(root, {force: true, recursive: true});}
});

test("a cancelled observation returns the origins read so far as partial", async () => {
  const root = buildStore();
  try {
    const result = await readFleetResourcesV1({storeRoot: root, nowMs: fixture.nowMs, signal: AbortSignal.abort(), concurrency: 1});
    expect(result.partial).toBe(true);
    expect(Object.keys(result.machines).length).toBeLessThan(4);
    expect(validate(result)).toBe(true);
  } finally {rmSync(root, {force: true, recursive: true});}
});

test("a stale source is dropped while another source is fresh, and kept when all are stale", () => {
  const ring = new Map([["host.cpu.busy", {count: 1, min: 40, max: 40, sum: 40, last: 40, atMs: 1000}]]);
  expect(projectMachineV1(undefined, ring, 1000 + 120000, 60000).cpu.busy).toBe(0.4);
  expect(projectMachineV1(undefined, ring, 1000 + 120000, 60000).fresh).toBe(false);
  expect(projectMachineV1({atMs: 1000 + 119000, total: 9, available: 5, compressed: null, swap: null, pressure: null}, ring, 1000 + 120000, 60000).cpu.busy).toBeNull();
  expect(projectMachineV1({atMs: 1000 + 119000, total: 9, available: 5, compressed: null, swap: null, pressure: null}, ring, 1000 + 120000, 60000).memory.availableBytes).toBe(5);
});

const naive = (file: string) => {
  const data = readFileSync(file), word = data.readUInt32LE(4);
  const header = {version: word & 0xffff, step: data.readUInt32LE(8), slots: data.readUInt32LE(12), series: data.readUInt32LE(16), names: data.readUInt32LE(20), stride: data.readUInt32LE(24), base: data.readUInt32LE(28)};
  const names = data.subarray(64, 64 + header.names).toString("utf8").split("\n");
  let newest = 0, at = -1;
  for (let slot = 0; slot < header.slots; slot++) {const stamp = Number(data.readBigUInt64LE(header.base + slot * header.stride)); if (stamp > newest) {newest = stamp; at = slot;}}
  const out = new Map<string, number>();
  names.forEach((name, index) => {const position = header.base + at * header.stride + 8 + index * 36; if (data.readUInt32LE(position) > 0) out.set(name, data.readDoubleLE(position + 28));});
  return {header, names, newest, out};
};

test.skipIf(!existsSync(join(LIVE, "v1", "origins")))("the decoder reads a real ring of the live store exactly like an independent whole-file decoder", async () => {
  const origins = readdirSync(join(LIVE, "v1", "origins"));
  const source = origins.map(origin => join(LIVE, "v1", "origins", origin, "metrics", "t0.ring")).find(file => existsSync(file) && statSync(file).size > 1000000);
  if (source === undefined) return;
  const root = mkdtempSync(join(tmpdir(), "fleet-ring-"));
  try {
    const copy = join(root, "t0.ring");
    copyFileSync(source, copy);
    const expected = naive(copy), header = decodeRingHeaderV1(readFileSync(copy).subarray(0, 64))!;
    expect(header.slots).toBe(expected.header.slots);
    expect(header.stepMs).toBe(expected.header.step);
    expect(header.slotBytes).toBe(expected.header.stride);
    const tail = await readRingTailV1(copy, expected.names, 90);
    expect(expected.out.size).toBeGreaterThan(5);
    for (const [name, last] of expected.out) {expect(tail.get(name)?.last).toBe(last); expect(tail.get(name)?.atMs).toBe(expected.newest);}
    const machine = projectMachineV1(undefined, tail, expected.newest);
    expect(machine.cpu.busy).toBeGreaterThanOrEqual(0);
    expect(machine.cpu.busy).toBeLessThanOrEqual(1);
    expect(validateMachine(machine)).toBe(true);
  } finally {rmSync(root, {force: true, recursive: true});}
});

test("local sampling reports a busy share between 0 and 1 and used memory within the total", async () => {
  const machine = await sampleLocalResourcesV1({intervalMs: 120});
  expect(validateMachine(machine)).toBe(true);
  expect(machine.cpu.busy!).toBeGreaterThanOrEqual(0);
  expect(machine.cpu.busy!).toBeLessThanOrEqual(1);
  expect(machine.cpu.cores!).toBeGreaterThanOrEqual(1);
  expect(machine.memory.usedBytes!).toBeLessThanOrEqual(machine.memory.totalBytes!);
  expect(machine.memory.availableBytes! + machine.memory.usedBytes!).toBe(machine.memory.totalBytes!);
  expect(machine.fresh).toBe(true);
});
