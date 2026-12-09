/** 🧪️ TypeScript oracle of the native seeded lane: dumps the fingerprint and closure id, the closure record wire, the local record, the observed slots, the prefetch of a seeded lane against a deterministic fake fleet, the end-of-run publication and the run report into the vectors the Rust tests equal.
 * Run: node --experimental-transform-types lanes-seed-oracle.ts
 */
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const framework = join(import.meta.dirname, "../../../../../../../🧰️framework");
const library = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library");
const unitCache = join(library, "⚡️caching/🦀️cargo/🗃️unit-cache");
const seed = await import(join(unitCache, "🛰️fleet/🌱️seed/🟦️.ts"));
const wire = await import(join(unitCache, "🛰️fleet/📦️wire/🟦️.ts"));
const manifest = await import(join(unitCache, "🛰️fleet/📋️manifest/🟦️.ts"));
const launch = await import(join(unitCache, "🚪️launch/🟦️.ts"));
const staleness = await import(join(library, "🏗️build/🌐️remote-cache/🏷️retention/🍂️staleness/🟦️.ts"));
const cas = await import(join(library, "🏗️build/🗄️cas/🗃️store/🔁️sync/🟦️.ts"));
const out = join(library, "🏃️process/🦀️cargo/🛤️native/🌱️seeded-lane/🧪️tests/🧫️fixtures/🔣️.json");

const sha = (value: string | Uint8Array) => createHash("sha256").update(value).digest("hex");
const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");
const scratch: string[] = [];
const directory = (label: string) => { const path = mkdtempSync(join(tmpdir(), "seed-oracle-" + label + "-")); scratch.push(path); return path; };
const listing = (path: string) => { try { return Object.fromEntries(readdirSync(path).sort().map((name) => [name, sha(readFileSync(join(path, name)))])); } catch { return {}; } };

const unit = (patch: Record<string, unknown> = {}) => ({ provenance: { kind: "workspace", identity: "path+file:///work/semio/crates/a#a@0.1.0" }, manifest: "/work/semio/crates/a/Cargo.toml", packageName: "a", packageVersion: "0.1.0", name: "a", kind: "library", operation: "check", platform: null, features: ["z", "y"], profileDigest: "11", compiler: { digest: "c0" }, ...patch });
const registry = unit({ provenance: { kind: "registry", identity: "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0" }, manifest: "/home/u/.cargo/registry/src/x/serde-1.0.0/Cargo.toml", packageName: "serde", packageVersion: "1.0.0", name: "serde", platform: "aarch64-apple-darwin", features: [], compiler: null });
const graphs = [
  { name: "the vector graph", graph: { workspaceRoot: "/work/semio", units: [unit(), registry] } },
  { name: "unit order does not matter", graph: { workspaceRoot: "/work/semio", units: [registry, unit()] } },
  { name: "another checkout of the same request", graph: { workspaceRoot: "/other/place", units: [unit({ manifest: "/other/place/crates/a/Cargo.toml" }), registry] } },
  { name: "feature order does not matter", graph: { workspaceRoot: "/work/semio", units: [unit({ features: ["y", "z"] }), registry] } },
  { name: "another operation is another request", graph: { workspaceRoot: "/work/semio", units: [unit({ operation: "build" }), registry] } },
  { name: "no units", graph: { workspaceRoot: "/work/semio", units: [] } },
  { name: "non-ascii and astral names sort by code unit", graph: { workspaceRoot: "/w", units: [unit({ manifest: "/w/z/Cargo.toml", name: "é\u{1F600}\"q" }), unit({ manifest: "/w/a/Cargo.toml", name: "～~" })] } },
  { name: "a manifest outside the workspace root", graph: { workspaceRoot: "/work/semio", units: [unit({ manifest: "/elsewhere/crates/a/Cargo.toml" })] } },
  { name: "a workspace member at the root", graph: { workspaceRoot: "/work/semio", units: [unit({ manifest: "/work/semio/Cargo.toml" })] } },
].map((row: any) => { const fingerprint = seed.seedFingerprintV1(row.graph); return { ...row, fingerprint, closureId: seed.seedClosureIdV1(fingerprint) }; });

const slotsA = [sha("a"), sha("b"), sha("c")];
const wires = ["", "tool", sha("tool")].flatMap((toolchain) => [[slotsA[0]!], slotsA, []].map((slots) => {
  const declaration = staleness.declareV1({ kind: "input-manifest", toolchain, sources: [], externs: [] });
  const made = seed.seedRecordWireV1(graphs[0]!.closureId, slots, declaration);
  return { toolchain, slots, declaration, blobText: Buffer.from(made.blob).toString("utf8"), hash: made.hash, key: made.key, resultHex: hex(made.result), parsed: seed.parseSeedRecordV1(made.result) ?? null };
}));
const declarations = ["", "tool", sha("tool"), "É"].map((toolchain) => ({ toolchain, declaration: staleness.declareV1({ kind: "input-manifest", toolchain, sources: [], externs: [] }) }));

const encode = (value: unknown) => new TextEncoder().encode(JSON.stringify(value));
const resultOf = (stdout: Uint8Array) => { const digest = { hash: sha(stdout), size: stdout.length }; return wire.encodeActionResultV1({ files: [{ path: "inputs.json", digest, executable: false }], stdout: digest, slot: sha("slot") }); };
const parses = [
  ["a real record", resultOf(encode({ version: 1, slots: slotsA }))],
  ["duplicate slots are folded", resultOf(encode({ version: 1, slots: [slotsA[0], slotsA[0], slotsA[1]] }))],
  ["another version", resultOf(encode({ version: 2, slots: slotsA }))],
  ["a slot that is no digest", resultOf(encode({ version: 1, slots: ["xyz"] }))],
  ["a number among the slots", resultOf(encode({ version: 1, slots: [1] }))],
  ["slots that are no list", resultOf(encode({ version: 1, slots: "no" }))],
  ["stdout that is no JSON", resultOf(new TextEncoder().encode("{"))],
  ["bytes that are no message", new Uint8Array([255, 255, 255])],
  ["no bytes at all", new Uint8Array(0)],
].map(([name, bytes]: any) => ({ name, hex: hex(bytes), slots: seed.parseSeedRecordV1(bytes) ?? null }));

const decodes = [
  ["a unit result", wire.encodeActionResultV1({ files: [{ path: "unit.json", digest: wire.wireDigestOfV1(encode({ a: 1 })), executable: false }, { path: "out/a", digest: wire.wireDigestOfV1(encode({ b: 2 })), executable: true }], stdout: wire.wireDigestOfV1(encode("o")), stderr: wire.wireDigestOfV1(encode("e")), slot: sha("s") })],
  ["a result with the empty digest", wire.encodeActionResultV1({ files: [{ path: "empty", digest: wire.wireDigestOfV1(new Uint8Array(0)), executable: false }], slot: sha("s") })],
  ["a digest that is no hash", new Uint8Array([18, 8, 10, 1, 120, 18, 3, 10, 1, 120])],
  ["garbage", new Uint8Array([255, 255, 255, 255])],
  ["a file without a digest", new Uint8Array([18, 5, 10, 3, 97, 98, 99])],
].map(([name, bytes]: any) => { try { const result = wire.decodeActionResultV1(bytes); return { name, hex: hex(bytes), files: result.files.map((file: any) => ({ path: file.path, hash: file.digest.hash, size: file.digest.size, executable: file.executable })), stdout: result.stdout ? { hash: result.stdout.hash, size: result.stdout.size } : null, stderr: result.stderr ? { hash: result.stderr.hash, size: result.stderr.size } : null }; } catch (error: any) { return { name, hex: hex(bytes), error: true }; } });

const manifestIds = slotsA.map((slot) => ({ slot, id: manifest.manifestIdV1(slot) }));

const localRoot = directory("local");
const locals: any[] = [];
for (const [name, slots] of [["a record", slotsA], ["a longer record", [...slotsA, sha("d")]], ["no slots", []], ["a bad id", slotsA]] as [string, string[]][]) {
  const id = name === "a bad id" ? "nothex" : graphs[0]!.closureId;
  const written = seed.writeLocalSeedRecordV1(localRoot, id, slots);
  let text: string | null = null;
  try { text = readFileSync(seed.localSeedRecordPathV1(localRoot, id), "utf8"); } catch {}
  locals.push({ name, id, slots, written, text, read: seed.readLocalSeedRecordV1(localRoot, id) });
}
mkdirSync(join(localRoot, "seed-records"), { recursive: true });
for (const [name, body] of [["bad version", { version: 2, slots: slotsA }], ["dup", { version: 1, slots: [slotsA[0], slotsA[0]] }], ["bad slot", { version: 1, slots: ["x"] }]] as [string, unknown][]) {
  const id = sha("local-" + name);
  writeFileSync(seed.localSeedRecordPathV1(localRoot, id), JSON.stringify(body));
  locals.push({ name: "an existing file: " + name, id, raw: JSON.stringify(body), read: seed.readLocalSeedRecordV1(localRoot, id) });
}
writeFileSync(seed.localSeedRecordPathV1(localRoot, sha("local-garbage")), "{not json");
locals.push({ name: "an existing file: garbage", id: sha("local-garbage"), raw: "{not json", read: seed.readLocalSeedRecordV1(localRoot, sha("local-garbage")) });

const laneForSlots = directory("lane");
for (const slot of [slotsA[0], "nothex", slotsA[1], slotsA[0], slotsA[2], slotsA[1]] as string[]) seed.recordSeedSlotV1(laneForSlots, slot);
seed.recordSeedSlotV1(undefined, slotsA[0]);
const observed = { slots: [slotsA[0], "nothex", slotsA[1], slotsA[0], slotsA[2], slotsA[1]], text: readFileSync(join(seed.seedDirectoryV1(laneForSlots), "slots"), "utf8"), observed: seed.observedSeedSlotsV1(laneForSlots), missing: seed.observedSeedSlotsV1(directory("none")) };

type Slotkeys = Record<string, { key: string; storedAtMs: number }[]>;
type World = { usable: boolean; upload: boolean; state: string; slotKeys: Slotkeys; results: Record<string, string>; blobs: Record<string, string>; manifestIds: string[]; slotKeysSupported: boolean; storeBlob: boolean; storeResult: boolean };
const emptyWorld = (): World => ({ usable: true, upload: true, state: "ok", slotKeys: {}, results: {}, blobs: {}, manifestIds: [], slotKeysSupported: true, storeBlob: true, storeResult: true });
const NOW = 1_800_000_000_000;

function unitEntry(world: World, index: number, options: { storedAtMs?: number; blobs?: boolean; result?: "ok" | "miss" | "fault" | "garbage" } = {}) {
  const slot = sha("slot-" + index), key = sha("key-" + index), parts = [encode({ unit: index }), new TextEncoder().encode("out-a-" + index + "-".repeat(1000 + index)), new TextEncoder().encode("out-b-" + index)];
  const digests = parts.map((part) => wire.wireDigestOfV1(part));
  const result = wire.encodeActionResultV1({ files: [{ path: "unit.json", digest: digests[0]!, executable: false }, { path: "out/a", digest: digests[1]!, executable: false }, { path: "out/b", digest: digests[2]!, executable: true }], stdout: digests[2]!, slot });
  world.slotKeys[slot] = [{ key: sha("old-" + index), storedAtMs: 1 }, { key, storedAtMs: options.storedAtMs ?? NOW - 1000 }];
  const kind = options.result ?? "ok";
  world.results[sha("old-" + index)] = "miss";
  world.results[key] = kind === "ok" ? hex(result) : kind === "garbage" ? hex(new Uint8Array([255, 255, 255])) : kind;
  if (options.blobs !== false) parts.forEach((part, at) => { world.blobs[digests[at]!.hash] = hex(part); });
  return { slot, key, hashes: digests.map((digest) => digest.hash), parts };
}
function withRecord(world: World, closureId: string, slots: string[]) {
  const made = seed.seedRecordWireV1(closureId, slots, staleness.declareV1({ kind: "input-manifest", toolchain: "tool", sources: [], externs: [] }));
  world.slotKeys[closureId] = [{ key: sha("older-record"), storedAtMs: 5 }, { key: made.key, storedAtMs: NOW - 5 }];
  world.results[sha("older-record")] = "miss";
  world.results[made.key] = hex(made.result);
}

function client(world: World, calls: { getBlob: string[]; getResult: string[]; storeBlob: any[]; storeResult: any[] }) {
  const base: any = {
    settings: { upload: world.upload },
    usable: () => world.usable,
    state: () => world.state,
    getResult: async (key: string) => { calls.getResult.push(key); const value = world.results[key]; if (value === undefined || value === "miss") return "miss"; if (value === "fault") return "down"; return new Uint8Array(Buffer.from(value, "hex")); },
    getBlob: async (hash: string) => { calls.getBlob.push(hash); const value = world.blobs[hash]; return value === undefined ? undefined : new Uint8Array(Buffer.from(value, "hex")); },
    storeBlob: async (hash: string, bytes: Uint8Array) => { calls.storeBlob.push({ hash, bytes: hex(bytes) }); return world.storeBlob ? "stored" : "failed"; },
    storeResult: async (key: string, bytes: Uint8Array, slot: string) => { calls.storeResult.push({ key, slot, bytes: hex(bytes) }); return world.storeResult ? "stored" : "failed"; },
  };
  if (world.slotKeysSupported) base.slotKeys = async (slot: string) => world.slotKeys[slot] ?? [];
  return base;
}
const newCalls = () => ({ getBlob: [] as string[], getResult: [] as string[], storeBlob: [] as any[], storeResult: [] as any[] });
const sortedCalls = (calls: ReturnType<typeof newCalls>) => ({ getBlob: [...calls.getBlob].sort(), getResult: [...calls.getResult].sort() });

const closureId = graphs[0]!.closureId;
const seedRuns: any[] = [];
type Scenario = { name: string; world: World | null; prefetch?: boolean; local?: string[]; cancel?: boolean; clock?: "fixed" | "late"; preload?: string[]; twice?: boolean };
const scenarios: Scenario[] = [];
{
  const none = emptyWorld();
  scenarios.push({ name: "no client and no local record is off", world: null });
  scenarios.push({ name: "no client with a local record knows its slots", world: null, local: slotsA });
  scenarios.push({ name: "a fleet without a record is no-record", world: none });
  const unusable = emptyWorld(); unusable.usable = false; unusable.state = "down";
  scenarios.push({ name: "an unusable fleet falls back to the local record", world: unusable, local: slotsA });
  const unsupported = emptyWorld(); unsupported.slotKeysSupported = false;
  scenarios.push({ name: "a fleet that cannot list slots is unknown", world: unsupported });

  const all = emptyWorld(); const entries = [0, 1, 2].map((index) => unitEntry(all, index)); withRecord(all, closureId, entries.map((entry) => entry.slot));
  scenarios.push({ name: "a warm lane only reads the record", world: all, prefetch: false });
  scenarios.push({ name: "a cold lane prefetches every unit and a second run finds them present", world: all, prefetch: true, twice: true });
  {
    const id = manifest.manifestIdV1(entries[1]!.slot), served = manifest.manifestWireV1(manifest.manifestOfV1(["a"], ["E"]), staleness.declareV1({ kind: "input-manifest", toolchain: "t", sources: [], externs: [] }));
    scenarios.push({ name: "a unit manifest served by the fleet is counted", world: { ...all, results: { ...all.results, [id]: hex(served.result) }, manifestIds: [id] }, prefetch: true });
  }
  scenarios.push({ name: "a blob the local store holds is not downloaded", world: all, prefetch: true, preload: entries[0]!.parts.slice(1).map(hex) });

  const mixed = emptyWorld(); const known = [unitEntry(mixed, 0), unitEntry(mixed, 1, { storedAtMs: NOW - 3_000_000_000 }), unitEntry(mixed, 2, { blobs: false }), unitEntry(mixed, 3, { result: "miss" }), unitEntry(mixed, 4, { result: "fault" }), unitEntry(mixed, 5, { result: "garbage" })];
  const unlisted = sha("slot-unlisted");
  withRecord(mixed, closureId, [...known.map((entry) => entry.slot), unlisted]);
  scenarios.push({ name: "stale, missing, faulty and unreadable units are absent", world: mixed, prefetch: true });

  const late = emptyWorld(); const lateEntry = unitEntry(late, 0); withRecord(late, closureId, [lateEntry.slot]);
  scenarios.push({ name: "a clock past the deadline stops at once", world: late, prefetch: true, clock: "late" });
  scenarios.push({ name: "an aborted signal cancels", world: late, prefetch: true, cancel: true });
  scenarios.push({ name: "an absent record with the local one falls back", world: late, prefetch: true, local: [sha("x")] });
}
for (const scenario of scenarios) {
  const cacheRoot = directory("cache"), laneRoot = directory("laneroot"), casRoot = directory("cas");
  for (const bytes of scenario.preload ?? []) cas.putCasObjectSyncV1(casRoot, Buffer.from(bytes, "hex"));
  if (scenario.local) seed.writeLocalSeedRecordV1(cacheRoot, scenario.name === "an absent record with the local one falls back" ? sha("none") : closureId, scenario.local);
  const calls = newCalls();
  const controller = new AbortController(); if (scenario.cancel) controller.abort();
  let tick = 0;
  const nowMs = scenario.clock === "late" ? () => (tick++ === 0 ? NOW : NOW + 1_000_000_000) : () => NOW;
  const run = async () => {
    const result = await seed.seedLaneV1({ client: scenario.world === null ? undefined : client(scenario.world, calls), cacheRoot, laneRoot, closureId: scenario.name === "an absent record with the local one falls back" ? sha("none") : closureId, signal: controller.signal, prefetch: scenario.prefetch, casRoot, nowMs });
    return { stats: result.stats, record: result.record };
  };
  const first = await run();
  const firstCalls = sortedCalls(calls);
  const firstFiles = { ac: listing(join(seed.seedDirectoryV1(laneRoot), "ac")), cas: listing(join(seed.seedDirectoryV1(laneRoot), "cas")) };
  const second = scenario.twice ? await run() : undefined;
  seedRuns.push({ name: scenario.name, world: scenario.world, prefetch: scenario.prefetch ?? null, local: scenario.local ?? null, cancel: scenario.cancel ?? false, clock: scenario.clock ?? "fixed", preload: scenario.preload ?? [], twice: scenario.twice ?? false, closureId: scenario.name === "an absent record with the local one falls back" ? sha("none") : closureId, first, firstCalls, firstFiles, ...second ? { second, secondCalls: sortedCalls(calls), secondFiles: { ac: listing(join(seed.seedDirectoryV1(laneRoot), "ac")), cas: listing(join(seed.seedDirectoryV1(laneRoot), "cas")) } } : {} });
}

const finishes: any[] = [];
const finishScenarios: { name: string; world: World | null; succeeded: boolean; record: string[]; observed: string[]; toolchain: string }[] = [
  { name: "a failed run publishes nothing", world: emptyWorld(), succeeded: false, record: [], observed: [slotsA[0]!], toolchain: "t" },
  { name: "nothing new publishes nothing", world: emptyWorld(), succeeded: true, record: [slotsA[0]!], observed: [slotsA[0]!], toolchain: "t" },
  { name: "new slots without a fleet are saved locally", world: null, succeeded: true, record: [slotsA[0]!], observed: [slotsA[1]!, slotsA[2]!], toolchain: "t" },
  { name: "new slots are published to the fleet and saved locally", world: emptyWorld(), succeeded: true, record: [slotsA[0]!], observed: [slotsA[1]!, slotsA[0]!, slotsA[2]!], toolchain: "tool" },
  { name: "a fleet that may not write keeps only the local record", world: { ...emptyWorld(), upload: false }, succeeded: true, record: [], observed: [slotsA[1]!], toolchain: "t" },
  { name: "a blob the fleet refuses is unshared", world: { ...emptyWorld(), storeBlob: false }, succeeded: true, record: [], observed: [slotsA[1]!], toolchain: "t" },
  { name: "a result the fleet refuses is unshared", world: { ...emptyWorld(), storeResult: false }, succeeded: true, record: [], observed: [slotsA[1]!], toolchain: sha("tc") },
  { name: "an unusable fleet is unshared", world: { ...emptyWorld(), usable: false }, succeeded: true, record: [], observed: [slotsA[1]!], toolchain: "t" },
];
for (const scenario of finishScenarios) {
  const cacheRoot = directory("fin-cache"), laneRoot = directory("fin-lane");
  for (const slot of scenario.observed) seed.recordSeedSlotV1(laneRoot, slot);
  const calls = newCalls();
  const result = await seed.finishSeedV1({ client: scenario.world === null ? undefined : client(scenario.world, calls), cacheRoot, laneRoot, closureId, record: scenario.record, toolchain: scenario.toolchain, succeeded: scenario.succeeded });
  let local: string | null = null;
  try { local = readFileSync(seed.localSeedRecordPathV1(cacheRoot, closureId), "utf8"); } catch {}
  finishes.push({ ...scenario, result, local, calls: { storeBlob: calls.storeBlob, storeResult: calls.storeResult } });
}

const reports: any[] = [];
{
  const cacheRoot = directory("report-cache"), events = join(cacheRoot, "x"), laneRoot = directory("report-lane");
  mkdirSync(events, { recursive: true });
  const row = (kind: string, crate: string, key: string, atMs: number, lane = "lane1") => JSON.stringify({ lane, atMs, kind, crate, key });
  const lane = ["{broken", row("hit", "a", "k1", 100), row("hit", "a", "k1", 101), row("remote-hit", "b", "k2", 102), row("miss", "c", "k3", 103), row("miss", "d", "k4", 104), row("script-hit", "e build script", "k5", 105), row("script-hit", "e build script", "k5", 106), row("miss", "f", "k6", 50), row("hit", "z", "k9", 100, "other"), "", row("remote-hit", "g", "k7", 107), row("hit", "g", "k7", 108)];
  writeFileSync(join(events, "lane1.jsonl"), lane.join("\n") + "\n");
  writeFileSync(join(events, "offload.jsonl"), [row("offload-run", "d", "k4", 110), row("offload-run", "h build script", "k8", 111), row("offload-run", "c", "k3x", 112), row("offload-run", "i", "k10", 10)].join("\n") + "\n");
  mkdirSync(seed.seedDirectoryV1(laneRoot), { recursive: true });
  writeFileSync(join(seed.seedDirectoryV1(laneRoot), "used.log"), ["ac " + sha("1"), "ac " + sha("1"), "ac " + sha("2"), "cas " + sha("3"), "local " + sha("4")].join("\n") + "\n");
  for (const sinceMs of [0, 102, 109, 1000]) reports.push({ sinceMs, report: seed.seedRunReportV1({ cacheRoot, lane: "lane1", laneRoot, sinceMs }), lines: { lane: lane.join("\n") + "\n" } });
  const second = directory("report-empty");
  reports.push({ sinceMs: 0, empty: true, report: seed.seedRunReportV1({ cacheRoot: second, lane: "lane1", laneRoot: second, sinceMs: 0 }) });
  (reports[0] as any).events = { lane: readFileSync(join(events, "lane1.jsonl"), "utf8"), offload: readFileSync(join(events, "offload.jsonl"), "utf8"), used: readFileSync(join(seed.seedDirectoryV1(laneRoot), "used.log"), "utf8") };
}

const texts = (["seedProgress", "seedDone", "seedNone", "seedLocal", "seedLocalSaved", "seedPublished", "runReport"] as const).map((kind) => {
  const parameters: Record<string, string | number> = { done: 3, total: 9, mebibytes: 12, seconds: 4, fetched: 8, blobs: 20, absent: 1, stopped: " (timeout)", reason: "down", slots: 7, added: 2, local: 1, fleet: 5, prefetched: 4, compiled: 2, offloaded: 1, scripts: 3 };
  return { kind, parameters, en: launch.laneMessageV1(kind, parameters, "en"), de: launch.laneMessageV1(kind, parameters, "de") };
});

writeFileSync(out, JSON.stringify({ version: 1, now: NOW, graphs, wires, declarations, parses, decodes, manifestIds, locals, observed, seedRuns, finishes, reports, texts }, null, 1) + "\n");
for (const path of scratch) rmSync(path, { recursive: true, force: true });
console.log("seed vectors written", out);
