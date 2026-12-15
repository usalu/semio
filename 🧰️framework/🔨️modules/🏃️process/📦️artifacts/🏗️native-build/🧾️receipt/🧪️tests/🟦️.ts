import {hermeticScratchRootV1} from "../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import { Database } from "bun:sqlite";
import { closeReleaseProvenanceV1 } from "../../🧩️component-pass/📦️partial-provenance/🟦️.ts";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import deepEqual from "fast-deep-equal";
import { blake3 } from "@noble/hashes/blake3.js";
import { sha256 as nobleSha256 } from "@noble/hashes/sha2.js";
import throttle from "lodash/throttle";
import partition from "lodash/partition";
import pMap from "p-map";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, statSync, utimesSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { CurrentPhysicalOwnerV1, mapBoundedV1, type CurrentPhysicalPortV1 } from "@semio-tech/framework-filesystem/observation/current";
import { churnProtocolV1, concurrentEditV1, ConcurrentEditErrorV1 } from "@semio-tech/framework-filesystem/observation/churn";
import { CargoProvenanceSessionV1, portProvenanceCustodyV1, sharedProvenanceCustodyV1, writeCompletedCargoInvocationProvenanceV1 } from "../../🟦️.ts";
import {
  CARGO_PROVENANCE_PHYSICAL_BUDGET_V1,
  CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1,
  CargoProvenanceStreamV1,
  cargoCompilerIdentityV1,
  cargoDepInfoChecksumsV1,
  cargoCompilerDepInfoV1,
  cargoDepInfoResolvedChecksumsV1,
  cargoDepInfoResolvedSourcesV1,
  cargoDepInfoSourcesV1,
  cargoProvenancePhysicalControlV1,
  cargoProvenanceMerkleRootV1,
  cargoProvenanceProgressSinkV1,
  cargoUnitLeafV1,
  decodeCargoProvenanceV1,
  encodeCargoProvenanceV1,
  type CargoDepInfoV1,
  type CargoProvenanceV1,
} from "../🟦️.ts";
import { progressDeadlinePolicyV1 } from "../../../../⏱️budget/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("🧫️fixtures/🔣️.json", import.meta.url), "utf8"));
const schema = JSON.parse(readFileSync(new URL("../🧬️schema/🔣️.json", import.meta.url), "utf8"));
const artifacts = hermeticScratchRootV1("native-build");
if (!artifacts) throw Error("Caller-owned SEMIO_TEST_ARTIFACT_DIR is required");
const admit = new Ajv({ strict: true }).compile(schema);
const sha256 = (value: Uint8Array | string): string => createHash("sha256").update(value).digest("hex");

test("the language-neutral fixture encodes to its exact documents and decodes back, validated by Ajv", async () => {
  expect(fixture.cases.length).toBeGreaterThan(2);
  for (const row of fixture.cases) {
    const document = JSON.parse(await encodeCargoProvenanceV1(row.observation));
    expect(deepEqual(document, row.document), row.name).toBe(true);
    expect(admit(row.document), row.name + JSON.stringify(admit.errors)).toBe(true);
    const decoded = decodeCargoProvenanceV1(JSON.stringify(row.document));
    expect(deepEqual(JSON.parse(JSON.stringify(decoded)), row.observation), row.name).toBe(true);
    expect(deepEqual(JSON.parse(await encodeCargoProvenanceV1(decoded)), row.document), row.name + " re-encodes identically").toBe(true);
  }
});

test("every refused fixture document fails both the portable schema and the decoder", () => {
  expect(fixture.refusals.length).toBeGreaterThan(5);
  for (const row of fixture.refusals) {
    expect(admit(row.document), row.name).toBe(row.schemaAdmits);
    expect(() => decodeCargoProvenanceV1(JSON.stringify(row.document)), row.name).toThrow("cargo-provenance-receipt");
  }
  expect(() => decodeCargoProvenanceV1("{")).toThrow("not valid JSON");
  expect(() => decodeCargoProvenanceV1("[]")).toThrow("must be an object");
});

test("dep-info is kept as its parsed sources and rustc checksums, never as text", () => {
  for (const row of fixture.depInfo) {
    expect(cargoDepInfoSourcesV1(row.text), JSON.stringify(row.text)).toEqual(row.sources);
    expect(cargoDepInfoChecksumsV1(row.text), JSON.stringify(row.text)).toEqual(row.checksums);
  }
  const bytes = Buffer.from("pub fn owned() {}\n");
  const text = `owner.rlib: /w/a.rs\n# checksum:blake3=${Buffer.from(blake3(bytes)).toString("hex")} file_len:${bytes.length} a.rs\n`;
  const parsed = { baseDirectory: "/w", sources: cargoDepInfoSourcesV1(text), checksums: cargoDepInfoChecksumsV1(text) };
  expect(cargoDepInfoResolvedChecksumsV1(parsed)).toEqual([{ path: resolve("/w/a.rs"), blake3: Buffer.from(blake3(bytes)).toString("hex"), length: bytes.length }]);
  expect(cargoDepInfoResolvedSourcesV1(parsed)).toEqual([resolve("/w/a.rs")]);
  expect(() => cargoDepInfoResolvedSourcesV1({ ...parsed, baseDirectory: null })).toThrow("cargo-dep-info-has-no-base-directory");
});

test("checked rustc dep-info owns the unit sources when Cargo also reports an uplift", () => {
  for (const row of fixture.compilerDepInfo) {
    const depInfo: CargoDepInfoV1[] = row.candidates.map((candidate: { name: string; text: string }) => ({
      path: resolve(candidate.name),
      sha256: sha256(candidate.text),
      baseDirectory: resolve("."),
      sources: cargoDepInfoSourcesV1(candidate.text),
      checksums: cargoDepInfoChecksumsV1(candidate.text),
    }));
    const [checked] = partition(depInfo, record => record.checksums.length > 0);
    const ownsTarget = checked.some(record => record.checksums.some(checksum => checksum.path === row.targetSource));
    const actual = cargoCompilerDepInfoV1(depInfo, resolve(row.targetSource));
    expect(actual).toEqual(ownsTarget ? checked : depInfo);
    expect(actual.flatMap(record => record.sources)).toEqual(row.expectedSources);
  }
});

test("binary dep-info discovery accepts only a matching Rust executable and target checksum", async () => {
  const spec = fixture.binaryDepInfoDiscovery;
  const hash = (bytes: string) => Buffer.from(nobleSha256(Buffer.from(bytes))).toString("hex");
  for (const row of spec.cases) {
    const root = mkdtempSync(join(artifacts, "dep-")), build = join(root, "b");
    const manifest = join(root, "Cargo.toml"), target = join(root, "main.rs"), transitive = join(root, "value.rs");
    const binaries = join(root, "t", "release"), originals = join(build, "release", "build", spec.package, "unit", "out");
    mkdirSync(binaries, { recursive: true });
    mkdirSync(originals, { recursive: true });
    const announced = join(binaries, row.announced), internal = join(originals, row.internal);
    const uplift = join(binaries, spec.package + ".d"), compiler = join(originals, "sample_descriptor.d");
    const internalBytes = row.sameBytes ? spec.announcedBytes : spec.lookalikeBytes;
    const checksumSource = row.checksumSource === "target" ? target : transitive;
    const checksumBytes = Buffer.from(row.checksumSource === "target" ? spec.targetBytes : spec.upliftBytes);
    writeFileSync(manifest, `[package]\nname = "${spec.package}"\nversion = "0.1.0"\n`);
    writeFileSync(target, spec.targetBytes);
    writeFileSync(transitive, spec.upliftBytes);
    writeFileSync(announced, spec.announcedBytes);
    writeFileSync(internal, internalBytes);
    writeFileSync(uplift, `${announced}: main.rs value.rs\n`);
    writeFileSync(compiler, `${internal}: main.rs\n# checksum:blake3=${Buffer.from(blake3(checksumBytes)).toString("hex")} file_len:${checksumBytes.length} ${row.checksumSource === "target" ? "main.rs" : "value.rs"}\n`);
    const independent = row.kind === "bin" && hash(spec.announcedBytes) === hash(internalBytes) && checksumSource === target;
    expect(independent ? "compiler" : "uplift", row.name).toBe(row.expected);
    const message = { reason: "compiler-artifact", package_id: `path+file:///fixture#${spec.package}@0.1.0`, manifest_path: manifest, target: { name: spec.package, kind: [row.kind], src_path: target }, filenames: [announced], executable: announced };
    const session = new CargoProvenanceSessionV1(portProvenanceCustodyV1(physicalFor(root)));
    try {
      const invocation = { manifest, cwd: root, command: "cargo", args: ["build", "--profile", "release"], buildDirectory: build, builtAtMs: Date.now(), status: 0, cancelled: false, units: [{ message, evidence: { version: 1, kind: "discovery", paths: [], producer: null } }], buildScripts: [] };
      const staged = await session.write(join(root, "receipt.json"), invocation, new Map(), join(root, "cargo-home"));
      const unit = staged.units[0]!;
      expect(unit.artifacts[0]?.sha256, row.name).toBe(hash(spec.announcedBytes));
      expect(unit.depInfo.map(dep => dep.path), row.name).toEqual(independent ? [uplift, compiler] : [uplift]);
      const selected = cargoCompilerDepInfoV1(unit.depInfo, target);
      expect(selected.map(dep => dep.path), row.name).toEqual([independent ? compiler : uplift]);
      expect(selected.flatMap(cargoDepInfoResolvedSourcesV1), row.name).toEqual(independent ? [target] : [target, transitive]);
    } finally {
      await session.discard();
    }
  }
});

test("decoded records share their interned inputs and witnesses instead of copying them", () => {
  const row = fixture.cases.find((value: { name: string }) => value.name.startsWith("resource-witnesses"));
  const decoded = decodeCargoProvenanceV1(JSON.stringify(row.document));
  expect(decoded.compilerResources[1]!.resources[0]).toBe(decoded.compilerResources[0]!.resources[0]);
  expect(decoded.compilerResources[1]!.resources[2]).toBe(decoded.compilerResources[0]!.resources[0]);
  expect(decoded.compilerResources[0]!.producerUnit).toBe(decoded.units[1]!.message);
  expect(decoded.compilerResources[0]!.callerUnit).toBe(decoded.units[0]!.message);
  expect(decoded.buildResources[0]!.resources[0]).toBe(decoded.compilerResources[0]!.resources[0]);
  const shared = fixture.cases.find((value: { name: string }) => value.name.startsWith("units-share"));
  const units = decodeCargoProvenanceV1(JSON.stringify(shared.document)).units;
  expect(units[1]!.inputs[1]).toBe(units[0]!.inputs[0]);
});

test("the stream refuses out-of-order sections and conflicting input observations", async () => {
  const sink = { write: async () => undefined };
  const header = fixture.cases[0].observation;
  const early = new CargoProvenanceStreamV1(sink);
  await expect(early.unit({ message: {}, observedAtMs: 1, depInfo: [], inputs: [], artifacts: [] })).rejects.toThrow("out of order");
  const stream = new CargoProvenanceStreamV1(sink);
  await stream.begin(header);
  await expect(stream.begin(header)).rejects.toThrow("out of order");
  await expect(stream.finish(1)).rejects.toThrow("out of order");
  const unit = { message: { name: "a" }, observedAtMs: 1, depInfo: [], artifacts: [] };
  await stream.unit({ ...unit, inputs: [{ path: "/w/a.rs", kind: "file", sha256: "1".repeat(64) }] });
  await expect(stream.unit({ ...unit, message: { name: "b" }, inputs: [{ path: "/w/a.rs", kind: "file", sha256: "2".repeat(64) }] })).rejects.toThrow("different digests");
  const witnessed = new CargoProvenanceStreamV1(sink);
  await witnessed.begin(header);
  await witnessed.buildScripts([]);
  await expect(witnessed.buildResource({ package_id: "p", out_dir: "/o", path: "/o/x", sha256: "1".repeat(64), observedAtMs: 1, resources: [{ input: { kind: "read", path: 7 } }] })).rejects.toThrow("must be a string");
});

test("the physical budget is the schema-declared finite law and the observation maximum covers the slowest measured observation", () => {
  const schema = JSON.parse(readFileSync(new URL("../🧬️schema/📏️physical-budget.json", import.meta.url), "utf8"));
  const budget = { version: 1, ...CARGO_PROVENANCE_PHYSICAL_BUDGET_V1 };
  expect(new Ajv({ strict: true }).validate(schema, budget)).toBe(true);
  expect(new Ajv({ strict: true }).validate(schema, { ...budget, deadlineMs: 1 })).toBe(false);
  const slowestMeasuredMs = 600000;
  expect(progressDeadlinePolicyV1("native-observation", 1, {}).maximumMilliseconds).toBeGreaterThanOrEqual(3 * slowestMeasuredMs);
});

test("the physical deadline spends only active observation time: an hour-long gap before the final recheck starts a new phase, a stalled phase still expires", () => {
  let now = 0;
  const gap = 60000, deadline = 120000, control = cargoProvenancePhysicalControlV1({ cancelled: () => false, deadlineMs: deadline, clock: () => now, onProgress: () => undefined });
  expect(control.remainingMs()).toBe(deadline);
  now += 3600000;
  expect(control.remainingMs()).toBe(deadline);
  now += gap; expect(control.remainingMs()).toBe(deadline - gap);
  for (let spent = gap; spent < deadline; spent += gap) now += gap, control.remainingMs();
  now += gap;
  expect(control.remainingMs()).toBeLessThanOrEqual(0);
});

test("the physical control is finite, owner-validated and bounded by the caller's own deadline", () => {
  const rows: unknown[] = [];
  const control = cargoProvenancePhysicalControlV1({ cancelled: () => false, remainingMs: () => 5, onProgress: (row) => rows.push(row) });
  expect(control.maxBytes).toBe(CARGO_PROVENANCE_PHYSICAL_BUDGET_V1.maxBytes);
  expect(control.maxWork).toBe(CARGO_PROVENANCE_PHYSICAL_BUDGET_V1.maxWork);
  expect(control.remainingMs()).toBeLessThanOrEqual(5);
  expect(cargoProvenancePhysicalControlV1({ cancelled: () => false, onProgress: () => undefined }).remainingMs()).toBeGreaterThan(progressDeadlinePolicyV1("native-observation", 1, {}).idleMilliseconds - 5000);
  expect(() => new CurrentPhysicalOwnerV1(artifacts, control)).not.toThrow();
  expect(CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1).toBeLessThanOrEqual(128 * 1024 * 1024);
});

test("provenance publication refuses original expiry when awaited recheck returns", async () => {
  const law = fixture.publicationDeadline, root = mkdtempSync(join(artifacts!, "e-")), manifest = join(root, "Cargo.toml"), receipt = join(root, "receipt.json");
  writeFileSync(manifest, law.manifest);
  const reference = new Ajv({ strict: true }).compile({ type: "number", maximum: 0 });
  expect(reference(law.remainingAfterRecheck)).toBe(true);
  const started = performance.now();
  let expired = false;
  const owner = new CurrentPhysicalOwnerV1(root, cargoProvenancePhysicalControlV1({ cancelled: () => false, remainingMs: () => expired ? law.remainingAfterRecheck : law.initialMilliseconds - (performance.now() - started), onProgress: () => undefined }));
  expect(await owner.digest(manifest)).toBe(Buffer.from(nobleSha256(Buffer.from(law.manifest))).toString("hex"));
  const port: CurrentPhysicalPortV1 = { control: owner.control, read: path => owner.read(path), digest: path => owner.digest(path), measure: path => owner.measure(path), directoryEntries: path => owner.directoryEntries(path), checkpoint: () => owner.checkpoint(), recheck: async () => { await owner.recheck(); expired = true; } };
  const session = new CargoProvenanceSessionV1(portProvenanceCustodyV1(port));
  try {
    await session.write(receipt, { manifest, cwd: root, command: "check", args: [], buildDirectory: null, builtAtMs: Date.now(), status: 0, cancelled: false, units: [], buildScripts: [] }, new Map(), root);
    await expect(session.close()).rejects.toThrow(new RegExp(law.expectedError, "u"));
    expect(existsSync(receipt)).toBe(law.expectedPublished);
  } finally { await session.discard(); }
});

test("exact-boundary provenance receipts keep every temporary materialized path inside the same portable cap", async () => {
  const law = fixture.publicationPaths, root = mkdtempSync(join(artifacts!, "b-")), manifest = join(root, "Cargo.toml"), receipt = join(root, "r".repeat(law.maximumUnits - root.length - 1));
  const validate = new Ajv({ strict: true }).compile({ type: "array", maxItems: law.maximumUnits, items: { type: "string", maxLength: 1 } });
  expect(receipt.length).toBe(law.maximumUnits);
  expect(validate(receipt.split(""))).toBe(true);
  writeFileSync(manifest, law.manifest);
  const observed = new Set<string>(), started = performance.now();
  const physical = new CurrentPhysicalOwnerV1(root, cargoProvenancePhysicalControlV1({ cancelled: () => false, remainingMs: () => 30000 - (performance.now() - started), onProgress: () => { for (const file of readdirSync(root).filter(name => name.endsWith(".tmp"))) observed.add(join(root, file)); } }));
  await writeCompletedCargoInvocationProvenanceV1(receipt, { manifest, cwd: root, command: "check", args: [], buildDirectory: null, builtAtMs: Date.now(), status: 0, cancelled: false, units: [], buildScripts: [] }, new Map(), root, () => physical);
  expect(observed.size).toBeGreaterThan(0);
  for (const path of observed) expect(validate(path.split("")), `Temporary path has ${path.length} UTF-16 units`).toBe(true);
  expect(existsSync(receipt)).toBe(law.expectedPublished);
  expect(readdirSync(root).filter(name => name.endsWith(".tmp"))).toEqual([]);
});

test("the progress sink admits one row per interval exactly like lodash throttle", () => {
  const vector = fixture.progress;
  let clock = 0;
  const admitted: number[] = [];
  const sink = cargoProvenanceProgressSinkV1(() => admitted.push(clock), vector.intervalMs, () => clock);
  for (const tick of vector.ticks) {
    clock = tick;
    sink({ phase: "read", bytes: 0, totalBytes: 0, work: tick });
  }
  expect(admitted).toEqual(vector.admitted);
  const reference: number[] = [];
  const original = Date.now;
  const throttled = throttle(() => reference.push(clock), vector.intervalMs, { leading: true, trailing: false });
  try {
    Date.now = () => clock;
    for (const tick of vector.ticks) {
      clock = tick;
      throttled();
    }
  } finally {
    Date.now = original;
    throttled.cancel();
  }
  expect(reference).toEqual(vector.admitted);
  for (const interval of [Number.NaN, Number.POSITIVE_INFINITY, -1]) expect(() => cargoProvenanceProgressSinkV1(() => undefined, interval)).toThrow("Finite progress interval");
  expect(() => cargoProvenanceProgressSinkV1(undefined as never)).toThrow("Finite progress interval");
});

test("a throttled progress sink never weakens cancellation and leaves the receipt bytes untouched", async () => {
  const root = mkdtempSync(join(artifacts, "t-"));
  const file = join(root, "a.rs");
  writeFileSync(file, "a");
  let cancelled = false;
  let seen = 0;
  const owner = new CurrentPhysicalOwnerV1(root, cargoProvenancePhysicalControlV1({ cancelled: () => cancelled, onProgress: cargoProvenanceProgressSinkV1(() => seen++, 3_600_000) }));
  expect(await owner.digest(file)).toBe(sha256("a"));
  expect(seen).toBe(1);
  cancelled = true;
  await expect(owner.digest(file)).rejects.toThrow("cancelled");
  expect(seen).toBe(1);
  const { invocation } = syntheticInvocation(root, 30, 3);
  const original = Date.now;
  const receipts: Buffer[] = [];
  let rows = 0;
  try {
    Date.now = () => 1_760_000_000_000;
    for (const onProgress of [() => undefined, cargoProvenanceProgressSinkV1(() => rows++)]) {
      const receipt = join(root, `receipt-${receipts.length}.json`);
      await writeCompletedCargoInvocationProvenanceV1(receipt, { ...invocation, buildDirectory: null }, new Map(), join(root, "cargo-home"), () => new CurrentPhysicalOwnerV1(root, cargoProvenancePhysicalControlV1({ cancelled: () => false, onProgress })));
      receipts.push(readFileSync(receipt));
    }
  } finally {
    Date.now = original;
  }
  expect(rows).toBeGreaterThan(0);
  expect(receipts[1]!.equals(receipts[0]!)).toBe(true);
});

test("bounded concurrency keeps item order, never exceeds its limit and starts nothing after a refusal, like p-map", async () => {
  const vector = fixture.bounded;
  const measure = async (map: (items: readonly number[], run: (item: number) => Promise<number>) => Promise<number[]>) => {
    let flight = 0;
    let peak = 0;
    const results = await map(vector.items, async (item) => {
      flight++;
      peak = Math.max(peak, flight);
      await Bun.sleep(vector.delays[item]!);
      flight--;
      return item * 2;
    });
    return { results, peak };
  };
  const ours = await measure((items, run) => mapBoundedV1(items, vector.limit, run));
  const reference = await measure((items, run) => pMap(items, run, { concurrency: vector.limit }));
  expect(ours.results).toEqual(vector.items.map((item: number) => item * 2));
  expect(reference.results).toEqual(ours.results);
  expect(ours.peak).toBe(vector.limit);
  expect(reference.peak).toBe(vector.limit);
  const events: string[] = [];
  let refusal: unknown;
  try {
    await mapBoundedV1(vector.items, vector.limit, async (item: number) => {
      events.push(`start:${item}`);
      await Bun.sleep(vector.delays[item]!);
      if (item === vector.failAt) {
        events.push(`fail:${item}`);
        throw Error(`refused ${item}`);
      }
      events.push(`done:${item}`);
      return item;
    });
  } catch (error) { refusal = error; }
  expect(refusal).toBeInstanceOf(Error);
  expect((refusal as Error).message).toBe(`refused ${vector.failAt}`);
  expect(events.slice(events.indexOf(`fail:${vector.failAt}`)).some((event) => event.startsWith("start:"))).toBe(false);
  const starts = events.filter((event) => event.startsWith("start:")).map((event) => Number(event.slice(6)));
  expect(starts).toEqual([...starts].sort((a, b) => a - b));
  for (const limit of [0, -1, 1.5, Number.NaN]) await expect(mapBoundedV1([1], limit, async (item) => item)).rejects.toThrow("Positive concurrency limit");
  expect(await mapBoundedV1([], 4, async (item: number) => item)).toEqual([]);
});

function syntheticInvocation(root: string, fileCount: number, unitCount: number) {
  const source = join(root, "src");
  mkdirSync(source, { recursive: true });
  const files: { path: string; bytes: Buffer }[] = [];
  for (let index = 0; index < fileCount; index++) {
    const path = join(source, `module-${index}.rs`);
    const bytes = Buffer.from(`pub const VALUE_${index}: u32 = ${index};\n`);
    writeFileSync(path, bytes);
    files.push({ path, bytes });
  }
  const manifest = join(root, "Cargo.toml");
  writeFileSync(manifest, '[workspace]\n[package]\nname="synthetic"\nversion="0.0.0"\n');
  const build = join(root, "build");
  mkdirSync(build, { recursive: true });
  let naive = 0;
  const units = [];
  for (let unit = 0; unit < unitCount; unit++) {
    const artifact = join(build, `libunit${unit}.rmeta`);
    writeFileSync(artifact, `artifact ${unit}`);
    const text = `${artifact}: ${files.map((file) => file.path).join(" ")}\n${files.map((file) => `# checksum:blake3=${Buffer.from(blake3(file.bytes)).toString("hex")} file_len:${file.bytes.length} ${file.path}`).join("\n")}\n`;
    writeFileSync(join(build, `libunit${unit}.d`), text);
    naive += text.length * 2 + files.length * 170;
    units.push({ message: { reason: "compiler-artifact", package_id: `path+file:///synthetic#unit${unit}@0.0.0`, manifest_path: manifest, target: { name: `unit${unit}`, kind: ["lib"], src_path: files[0]!.path }, filenames: [artifact] }, evidence: { version: 1, kind: "discovery", paths: [], producer: null } });
  }
  return { files, manifest, build, units, naive, invocation: { manifest, cwd: root, command: "cargo", args: ["build"], buildDirectory: build, builtAtMs: Date.now(), status: 0, cancelled: false, units, buildScripts: [] } };
}

const physicalFor = (root: string) => new CurrentPhysicalOwnerV1(root, cargoProvenancePhysicalControlV1({ cancelled: () => false, onProgress: () => undefined }));
const wrap = (port: CurrentPhysicalOwnerV1, overrides: Partial<CurrentPhysicalPortV1> = {}): CurrentPhysicalPortV1 => ({ control: port.control, read: (path) => port.read(path), digest: (path) => port.digest(path), measure: (path) => port.measure(path), directoryEntries: (path) => port.directoryEntries(path), checkpoint: () => port.checkpoint(), recheck: () => port.recheck(), ...overrides });

test("a large invocation is observed against real bytes and published as a small interned receipt, atomically", async () => {
  const root = mkdtempSync(join(artifacts, "w-"));
  const { files, units, naive, invocation } = syntheticInvocation(root, 800, 12);
  const receipt = join(root, "receipts", "cargo-unit-provenance-synthetic.json");
  const ledger = join(root, "build", "semio-cargo-provenance", "cargo-unit-provenance-synthetic.json");
  let unpublished = 0;
  const owner = physicalFor(root);
  const physical = wrap(owner, {
    recheck: async () => {
      expect(existsSync(receipt)).toBe(false);
      expect(existsSync(ledger)).toBe(false);
      const pending = readdirSync(join(root, "receipts")).filter((name) => name.endsWith(".tmp"));
      expect(pending.length).toBe(1);
      expect(() => JSON.parse(readFileSync(join(root, "receipts", pending[0]!), "utf8"))).not.toThrow();
      unpublished++;
      await owner.recheck();
    },
  });
  await writeCompletedCargoInvocationProvenanceV1(receipt, invocation, new Map(), join(root, "cargo-home"), () => physical);
  expect(unpublished).toBe(1);
  expect(readdirSync(join(root, "receipts")).filter((name) => name.endsWith(".tmp"))).toEqual([]);
  expect(readdirSync(join(root, "build", "semio-cargo-provenance"))).toEqual(["cargo-unit-provenance-synthetic.json"]);
  const bytes = readFileSync(receipt);
  expect(bytes.equals(readFileSync(ledger))).toBe(true);
  expect(bytes.length * 3).toBeLessThan(naive);
  const document = JSON.parse(bytes.toString("utf8"));
  expect(admit(document), JSON.stringify(admit.errors?.slice(0, 3))).toBe(true);
  expect(document.strings.length).toBeLessThan(files.length + 150);
  expect(document.inputs.length).toBeGreaterThanOrEqual(files.length);
  expect(document.inputs.length).toBeLessThan(files.length + 20);
  const observed = decodeCargoProvenanceV1(bytes.toString("utf8"));
  expect(observed.units.length).toBe(units.length);
  const first = observed.units[0]!;
  expect(first.inputs.length).toBe(files.length);
  expect(first.inputs.find((row) => row.path === files[5]!.path)!.sha256).toBe(sha256(files[5]!.bytes));
  expect(first.depInfo[0]!.sha256).toBe(sha256(readFileSync(first.depInfo[0]!.path)));
  expect(first.depInfo[0]!.baseDirectory).toBe(root);
  expect(first.depInfo[0]!.sources.length).toBe(files.length);
  expect(first.depInfo[0]!.checksums[7]).toEqual({ path: files[7]!.path, blake3: Buffer.from(blake3(files[7]!.bytes)).toString("hex"), length: files[7]!.bytes.length });
  expect(first.artifacts[0]!.sha256).toBe(sha256(readFileSync(String(first.message.filenames ? (first.message.filenames as string[])[0] : ""))));
  expect(observed.units[11]!.inputs[3]).toBe(first.inputs[3]);
  expect(JSON.stringify(observed)).not.toContain('"text"');
  expect(statSync(receipt).size).toBe(bytes.length);
});

test("a refused or failed observation leaves neither a receipt nor a temporary file", async () => {
  const root = mkdtempSync(join(artifacts, "f-"));
  const { invocation } = syntheticInvocation(root, 20, 2);
  const receipt = join(root, "receipts", "cargo-unit-provenance-refused.json");
  const recheckFails = wrap(physicalFor(root), {
    recheck: async () => {
      throw Error("Current physical bytes changed before transfer");
    },
  });
  await expect(writeCompletedCargoInvocationProvenanceV1(receipt, invocation, new Map(), join(root, "cargo-home"), () => recheckFails)).rejects.toThrow("changed before transfer");
  expect(readdirSync(join(root, "receipts"))).toEqual([]);
  expect(existsSync(join(root, "build", "semio-cargo-provenance"))).toBe(false);
  const starved = new CurrentPhysicalOwnerV1(root, { ...cargoProvenancePhysicalControlV1({ cancelled: () => false, onProgress: () => undefined }), maxWork: 40 });
  await expect(writeCompletedCargoInvocationProvenanceV1(receipt, invocation, new Map(), join(root, "cargo-home"), () => starved)).rejects.toThrow();
  expect(readdirSync(join(root, "receipts"))).toEqual([]);
});

test("the receipt document is decoded from the file the writer published for a changed source", async () => {
  const root = mkdtempSync(join(artifacts, "c-"));
  const { files, invocation } = syntheticInvocation(root, 6, 1);
  const receipt = join(root, "receipt.json");
  await writeCompletedCargoInvocationProvenanceV1(receipt, { ...invocation, buildDirectory: null }, new Map(), join(root, "cargo-home"), () => physicalFor(root));
  const observed: CargoProvenanceV1 = decodeCargoProvenanceV1(readFileSync(receipt, "utf8"));
  const before = observed.units[0]!.inputs.find((row) => row.path === files[2]!.path)!.sha256;
  writeFileSync(files[2]!.path, "changed\n");
  expect(sha256(readFileSync(files[2]!.path))).not.toBe(before);
  expect(before).toBe(sha256(files[2]!.bytes));
  expect(observed.invocationInputs.some((row) => row.path === join(root, "Cargo.toml") && row.sha256 === sha256(readFileSync(join(root, "Cargo.toml"))))).toBe(true);
});

test("Merkle roots equal the Python RFC 6962 oracle and a Noble SHA-256 recomputation, independent of leaf order", () => {
  const noble = (bytes: Uint8Array): Uint8Array => nobleSha256(bytes);
  const tree = (nodes: readonly Uint8Array[]): Uint8Array => {
    if (nodes.length === 1) return noble(new Uint8Array([0, ...nodes[0]!]));
    let split = 1;
    while (split * 2 < nodes.length) split *= 2;
    return noble(new Uint8Array([1, ...tree(nodes.slice(0, split)), ...tree(nodes.slice(split))]));
  };
  expect(fixture.merkle.length).toBeGreaterThan(4);
  for (const row of fixture.merkle) {
    expect(cargoProvenanceMerkleRootV1(row.leaves)).toBe(row.root);
    expect(cargoProvenanceMerkleRootV1([...row.leaves].reverse())).toBe(row.root);
    const independent = row.leaves.length === 0 ? noble(new Uint8Array()) : tree([...row.leaves].sort().map((leaf: string) => Uint8Array.from(Buffer.from(leaf, "hex"))));
    expect(Buffer.from(independent).toString("hex")).toBe(row.root);
  }
  expect(() => cargoProvenanceMerkleRootV1(["xyz"])).toThrow("SHA-256 hex");
});

test("one build session hashes every file once and rechecks it once however many invocations name it, and stages receipts semantically equal to one-shot receipts", async () => {
  const root = mkdtempSync(join(artifacts, "s-"));
  const { files, invocation } = syntheticInvocation(root, 40, 3);
  const control = () => cargoProvenancePhysicalControlV1({ cancelled: () => false, onProgress: () => undefined });
  const custody = sharedProvenanceCustodyV1(root, control), session = new CargoProvenanceSessionV1(custody);
  const passes = ["first", "second", "third"].map((name) => ({ name, receipt: join(root, "session", `cargo-unit-provenance-${name}.json`), invocation: { ...invocation, args: ["build", "-p", name] } }));
  for (const unit of invocation.units) await session.prefetch(unit.message);
  const staged = [];
  for (const pass of passes) staged.push(await session.write(pass.receipt, pass.invocation, new Map(), join(root, "cargo-home")));
  expect(passes.some((pass) => existsSync(pass.receipt))).toBe(false);
  await session.close();
  const reads = custody.files.observedReads();
  expect(reads.files.size).toBeGreaterThan(files.length);
  for (const [path, row] of reads.files) {
    expect(row.reads, path).toBe(2);
    expect(row.bytes, path).toBe(2 * statSync(path).size);
  }
  expect(reads.bytes).toBe([...reads.files.keys()].reduce((sum, path) => sum + 2 * statSync(path).size, 0));
  const strip = (value: CargoProvenanceV1): unknown => JSON.parse(JSON.stringify({ ...value, args: [], builtAtMs: 0, observedAtMs: 0, units: value.units.map((unit) => ({ ...unit, observedAtMs: 0 })), buildResources: value.buildResources.map((row) => ({ ...row, observedAtMs: 0 })), compilerResources: value.compilerResources.map((row) => ({ ...row, observedAtMs: 0 })) }));
  const oneShot = join(root, "one-shot.json");
  await writeCompletedCargoInvocationProvenanceV1(oneShot, passes[0]!.invocation, new Map(), join(root, "cargo-home"), () => physicalFor(root));
  const expected = strip(decodeCargoProvenanceV1(readFileSync(oneShot, "utf8")));
  for (const pass of passes) expect(deepEqual(strip(decodeCargoProvenanceV1(readFileSync(pass.receipt, "utf8"))), expected), pass.name).toBe(true);
  const roots = { repository: root, build: join(root, "build"), cargoHome: join(root, "cargo-home") };
  const leaves = staged[0]!.units.map((unit) => cargoUnitLeafV1(unit, roots));
  expect(staged[1]!.units.map((unit) => cargoUnitLeafV1(unit, roots))).toEqual(leaves);
  expect(new Set(leaves).size).toBe(invocation.units.length);
});

test("a session whose files changed before its final recheck publishes no receipt", async () => {
  const root = mkdtempSync(join(artifacts, "x-"));
  const { files, invocation } = syntheticInvocation(root, 8, 2);
  const custody = sharedProvenanceCustodyV1(root, () => cargoProvenancePhysicalControlV1({ cancelled: () => false, onProgress: () => undefined })), session = new CargoProvenanceSessionV1(custody);
  const receipt = join(root, "session", "cargo-unit-provenance-changed.json");
  await session.write(receipt, invocation, new Map(), join(root, "cargo-home"));
  writeFileSync(files[3]!.path, "pub const CHANGED: u32 = 0;\n");
  await expect(session.close()).rejects.toThrow("before transfer");
  expect(existsSync(receipt)).toBe(false);
  expect(readdirSync(join(root, "session"))).toEqual([]);
});

test("a session whose files were rewritten with identical bytes still publishes, and a refusal names the changed file", async () => {
  const root = mkdtempSync(join(artifacts, "t-"));
  const { files, invocation } = syntheticInvocation(root, 8, 2);
  const custody = sharedProvenanceCustodyV1(root, () => cargoProvenancePhysicalControlV1({ cancelled: () => false, onProgress: () => undefined })), session = new CargoProvenanceSessionV1(custody);
  const receipt = join(root, "session", "cargo-unit-provenance-touched.json");
  await session.write(receipt, invocation, new Map(), join(root, "cargo-home"));
  const before = statSync(files[3]!.path, { bigint: true });
  await new Promise(accept => setTimeout(accept, 20));
  writeFileSync(files[3]!.path, readFileSync(files[3]!.path));
  expect(statSync(files[3]!.path, { bigint: true }).mtimeNs).not.toBe(before.mtimeNs);
  await session.close();
  expect(existsSync(receipt)).toBe(true);
  const again = sharedProvenanceCustodyV1(root, () => cargoProvenancePhysicalControlV1({ cancelled: () => false, onProgress: () => undefined })), changed = new CargoProvenanceSessionV1(again);
  await changed.write(join(root, "session", "cargo-unit-provenance-named.json"), invocation, new Map(), join(root, "cargo-home"));
  writeFileSync(files[4]!.path, "pub const NAMED: u32 = 1;\n");
  await expect(changed.close()).rejects.toThrow(files[4]!.path);
});

const quiet = { sleep: async () => undefined, onRetry: () => undefined };

test("an observation that meets another process's edit is repeated from a fresh owner and publishes the receipt of the final state", async () => {
  const root = mkdtempSync(join(artifacts, "e-"));
  const { invocation } = syntheticInvocation(root, 20, 2);
  const receipt = join(root, "receipts", "cargo-unit-provenance-churn.json");
  let made = 0;
  const sleeps: number[] = [];
  await writeCompletedCargoInvocationProvenanceV1(receipt, invocation, new Map(), join(root, "cargo-home"), () => {
    const owner = physicalFor(root);
    return ++made > 1 ? owner : wrap(owner, { recheck: async () => { throw concurrentEditV1("roster", join(root, "src"), "Current directory changed before transfer", "snapshot"); } });
  }, { ...quiet, modifiedAgeMs: () => churnProtocolV1().quiet.windowMilliseconds, sleep: async (milliseconds: number) => { sleeps.push(milliseconds); } });
  expect(made).toBe(2);
  expect(sleeps).toEqual([churnProtocolV1().profiles.snapshot.backoffMs[0]!]);
  expect(decodeCargoProvenanceV1(readFileSync(receipt, "utf8")).units.length).toBe(invocation.units.length);
  expect(readdirSync(join(root, "receipts"))).toEqual(["cargo-unit-provenance-churn.json"]);
});

test("an edit that persists through every attempt fails the observation naming the path, with neither a receipt nor a temporary file", async () => {
  const root = mkdtempSync(join(artifacts, "p-"));
  const { invocation } = syntheticInvocation(root, 20, 2);
  const receipt = join(root, "receipts", "cargo-unit-provenance-persistent.json");
  const busy = join(root, "src", "busy.rs");
  let made = 0;
  const failure = await writeCompletedCargoInvocationProvenanceV1(receipt, invocation, new Map(), join(root, "cargo-home"), () => {
    made++;
    return wrap(physicalFor(root), { recheck: async () => { throw concurrentEditV1("bytes", busy, "Current physical bytes changed before transfer", "snapshot"); } });
  }, quiet).catch((error) => error);
  expect(failure).toBeInstanceOf(ConcurrentEditErrorV1);
  expect(failure.path).toBe(busy);
  expect(failure.message).toContain(busy);
  expect(failure.attempts).toBe(churnProtocolV1().profiles.snapshot.maximumAttempts);
  expect(made).toBe(churnProtocolV1().profiles.snapshot.maximumAttempts);
  expect(readdirSync(join(root, "receipts"))).toEqual([]);
});

test("prefetch skips outputs and dep-info Cargo uplifts after announcing a unit, so the final recheck never refuses them as appeared", async () => {
  const root = mkdtempSync(join(artifacts, "u-"));
  const release = join(root, "release");
  mkdirSync(release, { recursive: true });
  const wasm = join(release, "component.wasm"), dep = join(release, "component.d");
  writeFileSync(wasm, "\0asm");
  const custody = sharedProvenanceCustodyV1(root, () => cargoProvenancePhysicalControlV1({ cancelled: () => false, onProgress: () => undefined })), session = new CargoProvenanceSessionV1(custody);
  await session.prefetch({ filenames: [wasm, join(release, "late.wasm")] });
  writeFileSync(dep, `${wasm}: ${join(root, "src", "lib.rs")}\n`);
  writeFileSync(join(release, "late.wasm"), "\0asm");
  await session.close();
  expect(existsSync(dep)).toBe(true);
});

test("prefetch never pins a previous build's output or dep-info that Cargo then replaces in place, so a rebuilt component's final recheck passes", async () => {
  const root = mkdtempSync(join(artifacts, "r-"));
  const release = join(root, "release");
  mkdirSync(release, { recursive: true });
  const wasm = join(release, "component.wasm"), dep = join(release, "component.d"), past = new Date(Date.now() - 60_000);
  writeFileSync(wasm, "\0asm-previous");
  writeFileSync(dep, `${wasm}: ${join(root, "src", "previous.rs")}\n`);
  for (const file of [wasm, dep]) utimesSync(file, past, past);
  const custody = sharedProvenanceCustodyV1(root, () => cargoProvenancePhysicalControlV1({ cancelled: () => false, onProgress: () => undefined })), session = new CargoProvenanceSessionV1(custody);
  await session.prefetch({ filenames: [wasm] });
  writeFileSync(wasm, "\0asm-rebuilt");
  writeFileSync(dep, `${wasm}: ${join(root, "src", "rebuilt.rs")}\n`);
  await session.close();
  expect(readFileSync(dep, "utf8")).toContain("rebuilt.rs");
});

test("a failed native release seals a proven linked tree only while its observed artifact and source stay current", async () => {
  const cases = JSON.parse(readFileSync(new URL("./🧫️partial.json", import.meta.url), "utf8"));
  const db = new Database(":memory:");
  try {
    for (const row of cases) {
      const root = mkdtempSync(join(artifacts, "partial-"));
      const { files, invocation } = syntheticInvocation(root, 2, 1);
      const control = () => cargoProvenancePhysicalControlV1({ cancelled: () => false, onProgress: () => undefined });
      const session = new CargoProvenanceSessionV1(sharedProvenanceCustodyV1(root, control));
      const receipt = join(root, "session", "cargo-unit-provenance-closure.json");
      const synthetic = {...invocation, status:row.failed ? 101 : 0};
      const artifact = invocation.units[0]!.message.filenames[0]!;
      const staged = join(root, "staged.wasm");
      if (row.linked) writeFileSync(staged, readFileSync(artifact));
      const ready = row.linked ? [session.write(receipt, synthetic, new Map([[artifact, staged]]), join(root, "cargo-home"))] : [];
      await Promise.all(ready);
      expect(existsSync(receipt)).toBe(false);
      if (row.mutate) writeFileSync(files[0]!.path, "pub const CHANGED: u32 = 0;\n");
      const sql = db.query("SELECT (NOT ?1 OR (?2 AND ?3)) AND NOT ?4 AS accepts").get(
        Number(row.failed), row.linked, Number(row.browserRelease), Number(row.mutate),
      ) as {accepts:number};
      try {
        const result = closeReleaseProvenanceV1(session, ready, () => undefined, row);
        if (row.mutate) await expect(result).rejects.toThrow("before transfer");
        else expect(await result).toBe(row.expected);
        expect(existsSync(receipt)).toBe(Boolean(sql.accepts));
        if (row.expected) {
          const observed = decodeCargoProvenanceV1(readFileSync(receipt, "utf8"));
          expect(observed.status).toBe(synthetic.status);
          expect(observed.units[0]!.artifacts[0]!.stagedSha256).toBe(createHash("sha256").update(readFileSync(staged)).digest("hex"));
        }
      } finally {
        await session.discard();
      }
    }
  } finally { db.close(); }
});

test("a partial compiler resource capture normalizes to null identities and still encodes to a schema-valid receipt", async () => {
  const partial: any[] = [{ manifest: "/w/Cargo.toml" }, { source: "/w/lib.rs" }, { manifest: "/w/Cargo.toml", source: 7 }, [], "x", null, undefined, { manifest: "", source: "/w/lib.rs" }];
  for (const value of partial) {
    expect(cargoCompilerIdentityV1(value, false)).toBeNull();
    expect(cargoCompilerIdentityV1(value, true)).toBeNull();
  }
  expect(cargoCompilerIdentityV1({ manifest: "/w/Cargo.toml", source: "/w/lib.rs" }, true)).toBeNull();
  expect(cargoCompilerIdentityV1({ manifest: "/w/Cargo.toml", source: "/w/lib.rs", extra: 1 }, false)).toEqual({ manifest: "/w/Cargo.toml", source: "/w/lib.rs" });
  expect(cargoCompilerIdentityV1({ manifest: "/w/Cargo.toml", crate: "c", source: "/w/lib.rs", extra: 1 }, true)).toEqual({ manifest: "/w/Cargo.toml", crate: "c", source: "/w/lib.rs" });
  const chunks: string[] = [];
  const stream = new CargoProvenanceStreamV1({ write: async (chunk) => void chunks.push(chunk) });
  await stream.begin({ manifest: "/w/Cargo.toml", cwd: "/w", command: "cargo", args: [], buildDirectory: "/b", builtAtMs: 0, status: 1, cancelled: false });
  await stream.buildScripts([]);
  await stream.compilerResources("/b/r");
  await stream.compilerResource({ path: "/b/r/o.json", sha256: null, observedAtMs: 0, producer: cargoCompilerIdentityV1({ manifest: "/w/Cargo.toml" }, false), caller: cargoCompilerIdentityV1({ manifest: "/w/Cargo.toml", source: "/w/lib.rs" }, true), producerUnit: null, callerUnit: null, resources: [] });
  await stream.invocationInputs([]);
  await stream.finish(0);
  const decoded = decodeCargoProvenanceV1(chunks.join(""));
  expect(decoded.compilerResources[0]!.producer).toBeNull();
  expect(decoded.compilerResources[0]!.caller).toBeNull();
  expect(admit(JSON.parse(chunks.join(""))), JSON.stringify(admit.errors)).toBe(true);
});
