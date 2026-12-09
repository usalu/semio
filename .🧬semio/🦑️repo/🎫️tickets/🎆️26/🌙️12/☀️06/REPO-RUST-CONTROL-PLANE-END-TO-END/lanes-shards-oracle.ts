/** 🧪️ TypeScript oracle of the native image shards and the full-image recovery: dumps what the shard rule, the ledger fold, the birth event, the relief of a writer, the critical guard, the retries of the launcher and the full-lane verdict answer for fixed inputs into the vectors the Rust tests equal.
 * The pure shard arithmetic (keys, capacity, selection, aggregate, admission, paths) is equalled against the Python-oracled corpus of the shard module itself.
 * Run: node --experimental-transform-types lanes-shards-oracle.ts
 */
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const framework = join(import.meta.dirname, "../../../../../../../🧰️framework");
const library = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library");
const image = join(framework, "🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image");
const shard = await import(join(image, "🧩️shard/🟦️.ts"));
const relief = await import(join(image, "🪫️relief/🟦️.ts"));
const poolImage = await import(join(library, "⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts"));
const launch = await import(join(library, "⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts"));
const churn = await import(join(framework, "🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🔁️failure-churn/🟦️.ts"));
const diskFull = await import(join(framework, "🔨️modules/🏃️process/🆓️free-space/💽️disk-full/🟦️.ts"));
const launcher = await import(join(library, "🏃️process/🦀️cargo/🚪️launcher/🟦️.ts"));
const out = join(library, "🏃️process/🦀️cargo/🛤️native/🖼️image-shards/🧪️tests/🧫️fixtures/🔣️.json");

const GiB = 1073741824;
const attempt = <T>(run: () => T) => { try { return { value: run() }; } catch (error: any) { return { error: String(error.message) }; } };

const goodRoots = [{ prefix: "u/l", pattern: "^[a-z0-9]{1,12}$", needBytes: 8 * GiB }, { prefix: "j", pattern: "^[0-9a-f]{20}$", needBytes: 2 * GiB }];
const rule = (patch: Record<string, unknown> = {}) => ({ enabled: true, headroomPercent: 25, hostFreeReservePercent: 66, roots: goodRoots, ...patch });
const rules = [
  ["a valid rule", rule()],
  ["a rule with a maximum image", rule({ maximumImageBytes: 8 * GiB })],
  ["a root at the mount root", rule({ roots: [{ prefix: "", pattern: "^[a-z]+$", needBytes: GiB }] })],
  ["a missing field", { enabled: true, roots: goodRoots, headroomPercent: 25 }],
  ["an unknown field", rule({ extra: 1 })],
  ["a headroom above its maximum", rule({ headroomPercent: 1001 })],
  ["a reserve of zero", rule({ hostFreeReservePercent: 0 })],
  ["a maximum image below one gibibyte", rule({ maximumImageBytes: GiB - 1 })],
  ["no roots", rule({ roots: [] })],
  ["nine roots", rule({ roots: Array.from({ length: 9 }, (_, index) => ({ prefix: "r" + index, pattern: "^[a-z]$", needBytes: GiB })) })],
  ["an unanchored pattern", rule({ roots: [{ prefix: "a", pattern: "[a-z]+", needBytes: GiB }] })],
  ["a prefix with an empty segment", rule({ roots: [{ prefix: "a//b", pattern: "^[a-z]$", needBytes: GiB }] })],
  ["a prefix that starts with a dot", rule({ roots: [{ prefix: ".a", pattern: "^[a-z]$", needBytes: GiB }] })],
  ["a need below one mebibyte", rule({ roots: [{ prefix: "a", pattern: "^[a-z]$", needBytes: 1048575 }] })],
  ["equal prefixes overlap", rule({ roots: [{ prefix: "a/b", pattern: "^[a-z]+$", needBytes: GiB }, { prefix: "a/b", pattern: "^[0-9]+$", needBytes: GiB }] })],
  ["a root below a root whose pattern leads to it overlaps", rule({ roots: [{ prefix: "a", pattern: "^[a-z]+$", needBytes: GiB }, { prefix: "a/bc", pattern: "^[0-9]+$", needBytes: GiB }] })],
  ["a root below a root whose pattern does not lead to it is fine", rule({ roots: [{ prefix: "a", pattern: "^[0-9]+$", needBytes: GiB }, { prefix: "a/bc", pattern: "^[0-9]+$", needBytes: GiB }] })],
  ["a root above a root overlaps by its prefix", rule({ roots: [{ prefix: "a/bc", pattern: "^[0-9]+$", needBytes: GiB }, { prefix: "a", pattern: "^[bc]+$", needBytes: GiB }] })],
].map(([name, value]) => ({ name, rule: value, ...attempt(() => { shard.requireNativeImageShardRuleV1(value); return true; }) }));

const born = (id: string, key = id, capacityBytes = 4 * GiB, root = 0, path = "u/l/" + key) => ({ type: "born", id, key, root, path, capacityBytes, atMs: 1 });
const folds = [
  ["an empty log", []],
  ["births, growth, shrink and retirement", [born("pa"), born("pb", "pb", 8 * GiB), { type: "grown", id: "pa", capacityBytes: 6 * GiB, atMs: 2 }, { type: "grown", id: "pa", capacityBytes: 5 * GiB, atMs: 3 }, { type: "shrunk", id: "pb", capacityBytes: 5 * GiB, atMs: 4 }, { type: "shrunk", id: "pb", capacityBytes: 7 * GiB, atMs: 5 }, { type: "retired", id: "pa", atMs: 6 }]],
  ["a repeated birth of the same key is idempotent", [born("pa"), born("pa", "pa", 9 * GiB)]],
  ["a different key under a live id", [born("pa"), born("pa", "other")]],
  ["growth of an unknown id", [{ type: "grown", id: "zz", capacityBytes: 4 * GiB, atMs: 1 }]],
  ["shrink of an unknown id", [{ type: "shrunk", id: "zz", capacityBytes: 4 * GiB, atMs: 1 }]],
  ["retirement of an unknown id", [{ type: "retired", id: "zz", atMs: 1 }]],
  ["an event outside its schema", [{ ...born("pa"), extra: 1 }]],
  ["a capacity below the minimum", [born("pa", "pa", GiB - 1)]],
  ["an id outside its pattern", [born("PA")]],
  ["a root above seven", [born("pa", "pa", 4 * GiB, 8)]],
  ["a rebirth after retirement", [born("pa"), { type: "retired", id: "pa", atMs: 2 }, born("pa", "pa", 7 * GiB)]],
].map(([name, events]) => {
  const result = attempt(() => [...shard.nativeImageShardFoldV1(events as any).values()].map((row: any) => ({ id: row.id, key: row.key, root: row.root, path: row.path, capacityBytes: row.capacityBytes })));
  return { name, events, ...("error" in result ? { error: result.error } : { live: result.value }) };
});

const liveOf = (rows: any[]) => new Map(rows.map((row) => [row.id, { ...row, path: "u/l/" + row.key }]));
const birthRule = rule();
const births = ([
  ["a plain birth", { key: "pnew1", root: 0, capacityBytes: 8 * GiB, live: [] }],
  ["a hashed key", { key: "0123456789abcdef0123", root: 1, capacityBytes: 4 * GiB, live: [] }],
  ["a key that does not match its root", { key: "UPPER", root: 0, capacityBytes: 8 * GiB, live: [] }],
  ["an undeclared root", { key: "pnew1", root: 5, capacityBytes: 8 * GiB, live: [] }],
  ["a live id", { key: "pnew1", root: 0, capacityBytes: 8 * GiB, live: [{ id: "pnew1", key: "pnew1", root: 0, capacityBytes: 4 * GiB }] }],
  ["an unaligned capacity", { key: "pnew1", root: 0, capacityBytes: 8 * GiB + 1, live: [] }],
  ["a capacity below the minimum", { key: "pnew1", root: 0, capacityBytes: 0, live: [] }],
  ["a capacity above the cap", { key: "pnew1", root: 0, capacityBytes: 33 * GiB, live: [] }],
  ["a capacity above the commitment budget", { key: "pnew1", root: 0, capacityBytes: 8 * GiB, budgetBytes: 12 * GiB, live: [{ id: "pa", key: "pa", root: 0, capacityBytes: 6 * GiB }] }],
  ["a capacity within the commitment budget", { key: "pnew1", root: 0, capacityBytes: 6 * GiB, budgetBytes: 12 * GiB, live: [{ id: "pa", key: "pa", root: 0, capacityBytes: 6 * GiB }] }],
  ["a capacity above the host room", { key: "pnew1", root: 0, capacityBytes: 8 * GiB, hostRoomBytes: 4 * GiB, live: [] }],
] as [string, any][]).map(([name, input]) => ({
  name, input,
  ...(() => { const result = attempt(() => shard.nativeImageShardBirthEventV1({ rule: birthRule, platform: "darwin", live: liveOf(input.live), key: input.key, root: input.root, capacityBytes: input.capacityBytes, atMs: 7, ...input.budgetBytes === undefined ? {} : { budgetBytes: input.budgetBytes }, ...input.hostRoomBytes === undefined ? {} : { hostRoomBytes: input.hostRoomBytes } })); return "error" in result ? { error: result.error } : { event: result.value, line: JSON.stringify(result.value) }; })(),
}));

const ledgerEvents = [born("pa"), { type: "grown", id: "pa", capacityBytes: 6 * GiB, atMs: 2 }, { type: "shrunk", id: "pa", capacityBytes: 5 * GiB, atMs: 3 }, { type: "retired", id: "pa", atMs: 4 }, born("x1bd8fd47297", "ffffffffffffffffffff\"é", 4 * GiB, 1, "j/ffffffffffffffffffff\"é")];
const ledgerDirectory = mkdtempSync(join(tmpdir(), "shards-oracle-"));
for (const event of ledgerEvents) shard.appendNativeImageShardEventV1(ledgerDirectory, event);
const ledgerText = readFileSync(join(ledgerDirectory, "shards.jsonl"), "utf8");
rmSync(ledgerDirectory, { recursive: true, force: true });

const ENOSPC = () => Object.assign(new Error("ENOSPC: no space left on device, open '/x/a.json'"), { code: "ENOSPC" });
const other = () => Object.assign(new Error("EACCES: permission denied"), { code: "EACCES" });
type Facts = { image: string; partition: string; capacityBytes: number; availableBytes: number; innerFreeBytes: number; hostFreeBytes: number };
const baseFacts: Facts = { image: "sealed", partition: "/x", capacityBytes: 26 * GiB, availableBytes: 3 * GiB + 1, innerFreeBytes: 20 * GiB, hostFreeBytes: 30 * GiB };
const reliefScenarios: any[] = [
  { name: "a write that succeeds is untouched", writes: ["ok"] },
  { name: "another error passes through untouched", writes: ["other"] },
  { name: "one relief and the write succeeds", writes: ["full", "ok"], facts: baseFacts, reclaim: [5 * GiB] },
  { name: "the reserve file frees bytes, nothing is reclaimed", writes: ["full", "ok"], facts: baseFacts, release: true, reclaim: [0] },
  { name: "every attempt fails and the image is reported full", writes: ["full", "full", "full", "full"], facts: baseFacts, reclaim: [GiB, GiB, GiB] },
  { name: "no facts at all", writes: ["full", "full", "full", "full"], reclaim: [0, 0, 0] },
  { name: "a reclaim that throws counts as nothing", writes: ["full", "full", "ok"], facts: baseFacts, reclaim: ["throw", GiB] },
  { name: "another error during a retry passes through", writes: ["full", "other"], facts: baseFacts, reclaim: [0] },
  { name: "a writer that refuses the retry", writes: ["full"], facts: baseFacts, reclaim: [], retryable: false },
  { name: "a cancellation before the second attempt", writes: ["full", "full", "full"], facts: baseFacts, reclaim: [GiB, GiB], cancelAt: 3 },
  { name: "a host with plenty of room asks the floor", writes: ["full", "ok"], facts: { ...baseFacts, hostFreeBytes: 100 * GiB }, reclaim: [0] },
];
const reliefRuns = [];
for (const scenario of reliefScenarios) {
  const log: string[] = [];
  let writeIndex = 0, reclaimIndex = 0, checks = 0;
  const ports = {
    image: "sealed",
    facts: () => scenario.facts,
    ...scenario.release === undefined ? {} : { release: () => { log.push("release"); return scenario.release; } },
    reclaim: async (demand: number) => { log.push("reclaim:" + demand); const next = scenario.reclaim[reclaimIndex++]; if (next === "throw") throw new Error("no"); return next ?? 0; },
    sleep: async (milliseconds: number) => { log.push("sleep:" + milliseconds); },
    say: (kind: "retrying", values: Record<string, string | number>) => { log.push("say:" + relief.nativeImageReliefTextV1(kind, "en", values) + " | " + relief.nativeImageReliefTextV1(kind, "de", values)); },
    check: () => { checks++; if (scenario.cancelAt === checks) throw new Error("cancelled"); },
    ...scenario.retryable === false ? { retryable: () => false } : {},
  };
  const outcome: any = await relief.retryOnImageFullV1(() => { const step = scenario.writes[writeIndex++]; log.push("write:" + step); if (step === "full") throw ENOSPC(); if (step === "other") throw other(); return "done"; }, ports).then(() => ({ ok: true }), (error: any) => error?.facts ? { full: error.facts, message: error.message, code: error.code } : { error: String(error.message) });
  reliefRuns.push({ ...scenario, outcome, log });
}

const critical = [] as any[];
for (const [name, frees, collects] of [["above the watermark", [10 * GiB], true], ["below, collected and above", [GiB, 9 * GiB], true], ["below and still below", [GiB, 2 * GiB], true], ["below and the collection throws", [GiB, 9 * GiB], false]] as [string, number[], boolean][]) {
  let at = 0, collected = 0;
  const result: any = await relief.requireHostAboveCriticalV1({ partition: "/p", hostFreeBytes: () => frees[Math.min(at++, frees.length - 1)]!, collect: async () => { collected++; if (!collects) throw new Error("collect failed"); } }).then((free: number) => ({ free }), (error: any) => ({ error: error.message, code: error.code, freeBytes: error.freeBytes }));
  critical.push({ name, frees, collects, collected, result });
}

const executions = [["a command that is not full", [false]], ["full once, then fine", [true, false]], ["full twice with one retry", [true, true]], ["full twice with two retries", [true, true, false], 2], ["full always with three retries", [true, true, true, true], 3], ["no retries", [true], 0]] as [string, boolean[], number?][];
const retries = [];
for (const [name, sequence, count] of executions) {
  const log: string[] = [];
  let index = 0;
  await launch.retryWhenFullV1(async () => { const full = sequence[Math.min(index++, sequence.length - 1)]!; log.push("run:" + full); return { full }; }, { collect: async () => { log.push("collect"); }, stillFull: async () => { log.push("still"); } }, ...count === undefined ? [] : [count]);
  retries.push({ name, sequence, retries: count ?? null, log });
}

const flags = [false, true];
const decisions: any[] = [];
for (const full of flags) for (const shared of flags) for (const fresh of flags) for (const lane of flags) for (const verdict of ["grows", "capped"]) for (const remaining of flags) decisions.push({ full, shared, fresh, lane, verdict, remaining, decision: launcher.cargoLaneGrowthDecisionV1({ full, shared, fresh, lane, verdict, remaining }) });

const growthTraces = [];
for (const [attempts, runs] of [[3, 5], [0, 2], [1, 3]] as [number, number][]) {
  const seen: boolean[] = [];
  await launcher.retryCargoLaneGrowthV1(attempts, async (run: () => Promise<unknown>) => { for (let index = 0; index < runs; index++) await run(); return "x"; }, async (remaining: boolean) => { seen.push(remaining); return "x"; });
  growthTraces.push({ attempts, runs, seen });
}

const drifts = (n: number) => ({ path: "/d" + n, expected: "a" + n, observed: "b\"é" + n });
const passScenarios: any[] = [
  { name: "no drift", outcomes: [{ id: 0 }], drifts: [null] },
  { name: "one drift then clean", outcomes: [{ id: 0 }, { id: 1 }], drifts: [drifts(1), null] },
  { name: "every retry drifts: the suffixes run out", outcomes: [{ id: 0 }, { id: 1 }, { id: 2 }, { id: 3 }], drifts: [drifts(1), drifts(2), drifts(3), drifts(4)] },
  { name: "the same witness twice stops the retries", outcomes: [{ id: 0 }, { id: 1 }, { id: 2 }], drifts: [drifts(1), drifts(1), drifts(1)] },
  { name: "a refused admission", outcomes: [{ id: 0 }], drifts: [drifts(1)], refuse: true },
];
const passes = [];
for (const scenario of passScenarios) {
  const log: string[] = [];
  let index = 0, diagnosed = 0;
  const result: any = await churn.runCargoPassAttemptsV1(async (suffix: string, mayRetry?: (d: any) => boolean) => { log.push("compile:" + JSON.stringify(suffix) + ":" + (mayRetry === undefined ? "none" : "retry") + (mayRetry && scenario.drifts[0] ? ":" + mayRetry(scenario.drifts[0]) : "")); return scenario.outcomes[Math.min(index++, scenario.outcomes.length - 1)]; }, async () => { const drift = scenario.drifts[Math.min(diagnosed++, scenario.drifts.length - 1)]; log.push("diagnose:" + (drift?.path ?? "none")); return drift ?? undefined; }, async (drift: any, suffix: string) => { log.push("admit:" + drift.path + ":" + suffix); if (scenario.refuse) throw new Error("refused"); }).then((outcome: any) => ({ outcome }), (error: any) => ({ error: error.message }));
  passes.push({ name: scenario.name, drifts: scenario.drifts, outcomes: scenario.outcomes, refuse: scenario.refuse ?? false, result, log });
}

const rustRule = { enabled: true, headroomPercent: 25, hostFreeReservePercent: 66 };
const verdicts = ([
  { capacityBytes: 8 * GiB, usedBytes: 8 * GiB, peakBytes: 8 * GiB, hostFreeBytes: 200 * GiB },
  { capacityBytes: 8 * GiB, usedBytes: 8 * GiB, peakBytes: 12 * GiB, hostFreeBytes: 200 * GiB },
  { capacityBytes: 8 * GiB, usedBytes: 8 * GiB, peakBytes: 8 * GiB, hostFreeBytes: 3 * GiB },
  { capacityBytes: 8 * GiB, usedBytes: 8 * GiB, peakBytes: 8 * GiB, hostFreeBytes: 200 * GiB, budgetRoomBytes: 0 },
  { capacityBytes: 8 * GiB, usedBytes: 8 * GiB, peakBytes: 8 * GiB, hostFreeBytes: 200 * GiB, budgetRoomBytes: 3 * GiB },
  { capacityBytes: 32 * GiB, usedBytes: 32 * GiB, peakBytes: 40 * GiB, hostFreeBytes: 500 * GiB },
  { capacityBytes: 8 * GiB, usedBytes: 8 * GiB, peakBytes: 8 * GiB, hostFreeBytes: 60 * GiB, hostKeepBytes: 50 * GiB },
  { capacityBytes: 8 * GiB, usedBytes: 1 * GiB, peakBytes: 1 * GiB, hostFreeBytes: 200 * GiB },
] as any[]).flatMap((facts) => ["darwin", "linux", "win32"].map((platform) => ({ platform, rule: { ...rustRule, ...platform === "darwin" ? { maximumImageBytes: 16 * GiB } : {} }, facts, verdict: poolImage.laneFullVerdictV1(platform, { ...rustRule, ...platform === "darwin" ? { maximumImageBytes: 16 * GiB } : {} }, facts) })));

const diskTexts = ["ENOSPC", "write failed: No space left on device", "database or disk is full", "SQLITE_FULL", "Disk quota exceeded", "Not enough space on the disk", "the disk is full", "bathe disk is fullness", "the disk is full.", "Nicht genügend Speicherplatz auf dem Datenträger", "EDQUOT", "permission denied", "", "out of memory", "the DISK is FULL!"].map((text) => ({ text, full: diskFull.isDiskFullV1(text) }));

const texts = {
  full: [{ image: "sealed", partition: "/x", capacityBytes: 26 * GiB, availableBytes: 0, innerFreeBytes: Math.floor(20.25 * GiB), hostFreeBytes: Math.floor(0.25 * GiB), reclaimedBytes: Math.floor(1.35 * GiB), attempts: 3 }, { image: "w", partition: "", capacityBytes: 0, availableBytes: 0, innerFreeBytes: 0, hostFreeBytes: 0, reclaimedBytes: 0, attempts: 3 }].map((facts) => ({ facts, en: relief.nativeImageFullTextV1(facts, "en"), de: relief.nativeImageFullTextV1(facts, "de") })),
  refused: { en: shard.nativeImageShardRefusedTextV1("en", { key: "k", partition: "/p", free: "1.0 GiB", need: "2.0 GiB" }), de: shard.nativeImageShardRefusedTextV1("de", { key: "k", partition: "/p", free: "1.0 GiB", need: "2.0 GiB" }) },
  overcommitted: { en: shard.nativeImageShardOvercommittedTextV1("en", { key: "k", partition: "/p", committed: "3.0 GiB", budget: "4.0 GiB", need: "2.0 GiB" }), de: shard.nativeImageShardOvercommittedTextV1("de", { key: "k", partition: "/p", committed: "3.0 GiB", budget: "4.0 GiB", need: "2.0 GiB" }) },
  partial: { en: shard.nativeImageShardPartialTextV1("en", { failed: "1", total: "3", partition: "/p", ids: "a, b" }), de: shard.nativeImageShardPartialTextV1("de", { failed: "1", total: "3", partition: "/p", ids: "a, b" }) },
};

writeFileSync(out, JSON.stringify({ version: 1, rules, folds, births, ledger: { events: ledgerEvents, text: ledgerText }, reliefRuns, critical, retries, decisions, growthTraces, passes, verdicts, diskTexts, texts }, null, 1) + "\n");
console.log("shard vectors written", out);
