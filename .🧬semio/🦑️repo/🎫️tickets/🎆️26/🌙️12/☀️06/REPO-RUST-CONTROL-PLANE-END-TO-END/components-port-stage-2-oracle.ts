/** 🧪️ Oracle of components port stage 2 (the cargo component pass): runs the existing TypeScript decisions on generated inputs and writes the language-agnostic vectors the Rust crate reads.
 * `repo tools exec bun -- run <this file> [--check]` from the repository root; `--check` compares instead of writing. */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";

const ROOT = resolve(process.cwd());
const NB = `${ROOT}/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build`;
const check = process.argv.includes("--check");
const run = <T>(body: () => T) => { try { return { ok: body() ?? null } as const; } catch (error) { return { error: error instanceof Error ? error.message : String(error) } as const; } };

const pass = await import(`${NB}/🧩️component-pass/🟦️.ts`);
const warden = await import(`${NB}/🧯️warden-retry/🟦️.ts`);
const gate = await import(`${NB}/🧩️component-pass/💾️storage-gate/🟦️.ts`);

const passRow = (over: Record<string, unknown> = {}) => ({ id: "release-00", manifest: "/w/Cargo.toml", packages: [{ name: "a-component", manifest: "/w/a/Cargo.toml" }, { name: "b-component", manifest: "/w/b/Cargo.toml" }], target: "wasm32-wasip2", profile: "release", ...over });
const passes = [passRow(), passRow({ packages: [{ name: "a-component", manifest: "/w/a/Cargo.toml" }], profile: "prototype" }), passRow({ target: "wasm32-unknown-unknown" })];
const passArgs = passes.map((row) => ({ pass: row, args: pass.nativeBuildPassArgsV1(row), unitGraph: pass.nativeBuildUnitGraphArgsV1(row) }));

const artifact = (over: Record<string, unknown> = {}) => ({ reason: "compiler-artifact", package_id: "path+file:///w/a#a-component@0.1.0", manifest_path: "/w/a/Cargo.toml", target: { kind: ["cdylib"] }, filenames: ["/w/target/wasm32-wasip2/release/a_component.wasm"], ...over });
const artifactMessages = [
  artifact(), artifact({ reason: "build-script-executed" }), artifact({ target: { kind: ["lib"] } }), artifact({ target: undefined }), artifact({ filenames: ["/w/target/x.rlib"] }), artifact({ filenames: undefined }),
  artifact({ manifest_path: "/w/zzz/Cargo.toml" }), artifact({ manifest_path: undefined }), artifact({ manifest_path: "/w/b/../b/Cargo.toml", filenames: ["/other/b.wasm", "/w/target/b.wasm"] }),
  artifact({ filenames: ["/other/a.wasm", "/w/target/a.wasm"] }), artifact({ filenames: ["/w/target/a.wasm", "/other/a.wasm"] }),
];
const artifactCases = artifactMessages.map((message) => ({ message, targetDirectory: "/w/target", result: run(() => pass.componentArtifactV1(message, passRow(), "/w/target")) }));

const reuse = [[], [{ reason: "compiler-artifact", fresh: true }], [{ reason: "compiler-artifact", fresh: false }, { reason: "compiler-artifact", fresh: true }, { reason: "build-script-executed", fresh: true }, { reason: "compiler-artifact" }]];
const reusedUnits = reuse.map((messages) => ({ messages, result: pass.nativeBuildReusedUnitsV1(messages) }));

const jobBudget = ["jobserver", "stdio", "other"].flatMap((protocol) => [0, 1, 4, 16].map((tokens) => ({ protocol, tokens, cap: 3, result: pass.nativeBuildJobWorkerBudgetV1(protocol, tokens, (maximum: number) => Math.min(maximum, 3)) })));

const record = (over: Record<string, unknown> = {}) => ({ pid: 10, ancestors: [1, 2], atMs: 100, ...over });
const cancelRecords = [record(), record({ pid: 99, ancestors: [10] }), record({ pid: 99, ancestors: [7] }), record({ atMs: 50 }), record({ pid: 10, ancestors: [], atMs: 100 })];
const cargoCancels: unknown[] = [];
for (const status of [0, 1, 101]) for (const aborted of [true, false]) for (const pid of [10, 2, 3]) cargoCancels.push({ pid, startedMs: 80, status, aborted, records: cancelRecords, result: warden.cargoWardenCancelsV1(pid, 80, status, aborted, cancelRecords) });

const start = (over: Record<string, unknown> = {}) => ({ pid: 10, start: "t0", atMs: 100, ...over });
const planningRecords = [start(), start({ start: "t1" }), start({ atMs: 10 }), start({ pid: 11 })];
const planningCancels: unknown[] = [];
for (const child of [undefined, { pid: 10, start: "" }, { pid: 10, start: "t0" }]) for (const signal of [null, "SIGTERM", "SIGKILL"]) for (const aborted of [true, false])
  planningCancels.push({ child: child ?? null, startedMs: 80, signal, aborted, records: planningRecords, result: warden.cargoPlanningWardenCancelsV1(child, 80, signal, aborted, planningRecords) });

const passCancels: unknown[] = [];
for (const child of [undefined, { pid: 10, start: "" }, { pid: 10, start: "t0" }]) for (const signal of [null, "SIGTERM", "SIGKILL", "SIGINT"]) for (const aborted of [true, false]) for (const eligible of [true, false]) for (const rec of [null, start(), start({ start: "t9" }), start({ atMs: 10 }), start({ atMs: 900 }), start({ pid: 3 })])
  passCancels.push({ child: child ?? null, startedMs: 80, endedMs: 200, signal, aborted, eligible, record: rec, result: warden.componentPassWardenCancelV1(child, 80, 200, signal, aborted, eligible, rec) });

const stageRows = (...rows: [string, string, boolean][]) => rows.map(([component, stage, ok]) => ({ component, stage, ok }));
const replayStages = [stageRows(), stageRows(["p", "provenance", true]), stageRows(["p", "provenance", true], ["p", "reclaim", true]), stageRows(["p", "link", true]), stageRows(["p", "provenance", false]), stageRows(["q", "provenance", true])].map((stages) => ({ pass: "p", stages, result: warden.componentPassReplayStagesV1("p", stages) }));
const publishReplay = [stageRows(), stageRows(["p", "model", true], ["p", "transpile", true]), stageRows(["p", "browser", true]), stageRows(["p", "complete", true]), stageRows(["p", "browser", false], ["p", "complete", false]), stageRows(["p", "optimize", true], ["p", "browser", false])].map((stages) => ({ stages, result: warden.componentStageReplayV1(stages.map(({ stage, ok }) => ({ stage, ok }))) }));

const chain = (...messages: string[]) => messages.reduceRight<Error | undefined>((cause, message) => { const error = new Error(message); if (cause) Object.defineProperty(error, "cause", { value: cause }); return error; }, undefined);
const killedCases = [["failed"], ["x failed with signal SIGKILL"], ["outer", "inner signal SIGTERM"], ["signal SIGINT"], ["a", "b", "c", "d", "e", "f", "g", "h", "signal SIGKILL"], ["a", "b", "c", "d", "e", "f", "g", "signal SIGTERM"], ["resignal SIGKILLED"]]
  .map((messages) => ({ messages, result: warden.stageKilledBySignalV1(chain(...messages)) }));

const mount = (device: string, available: number) => ({ device, available });
const gateFacts = [
  { headroomBytes: 100, reserveBytes: 10, predictedBytes: 50, running: [] },
  { headroomBytes: 100, reserveBytes: 10, predictedBytes: 50, running: [{ id: "a", predictedBytes: 30, writtenBytes: 10 }] },
  { headroomBytes: 100, reserveBytes: 10, predictedBytes: 50, running: [{ id: "a", predictedBytes: 30, writtenBytes: 40 }, { id: "b", predictedBytes: 60, writtenBytes: 0 }] },
  { headroomBytes: 60, reserveBytes: 10, predictedBytes: 50, running: [] }, { headroomBytes: 59, reserveBytes: 10, predictedBytes: 50, running: [] }, { headroomBytes: 0, reserveBytes: 0, predictedBytes: 0, running: [] },
];
const storageGates = gateFacts.map((facts) => ({ facts, result: gate.storageGateV1(facts) }));
const storageCharges = [[30, 10], [10, 30], [0, 0], [5, 5]].map(([predictedBytes, writtenBytes]) => ({ predictedBytes, writtenBytes, result: gate.storageChargeBytesV1({ predictedBytes, writtenBytes }) }));
const growFacts = [
  { needBytes: 1000, running: 1, imageBytes: 4096, hostFreeBytes: 1e12, hostReserveBytes: 100, alignBytes: 512, initialBytes: 10 },
  { needBytes: 1000, running: 0, imageBytes: 4096, hostFreeBytes: undefined, hostReserveBytes: 100, alignBytes: 512, initialBytes: 10 },
  { needBytes: 1000, running: 0, imageBytes: 4096, hostFreeBytes: 1e12, hostReserveBytes: 100, alignBytes: 512, initialBytes: 10 },
  { needBytes: 1000, running: 0, imageBytes: 4096, hostFreeBytes: 6000, hostReserveBytes: 100, alignBytes: 512, initialBytes: 10 },
  { needBytes: 1024, running: 0, imageBytes: 1024, hostFreeBytes: 3000, hostReserveBytes: 100, alignBytes: 1024, initialBytes: 64 },
  { needBytes: 1, running: 0, imageBytes: 1024, hostFreeBytes: 2000, hostReserveBytes: 100, alignBytes: 1024, initialBytes: 64 },
];
const growDecisions = growFacts.map((facts) => ({ facts: JSON.parse(JSON.stringify(facts)), hostUnknown: facts.hostFreeBytes === undefined, result: gate.storageGrowDecisionV1(facts) }));
const mountSets = [[], [mount("root", 5)], [mount("a", 30), mount("b", 20)], [mount("root", 5), mount("a", 30)]];
const headrooms = mountSets.map((mounts) => ({ rootDevice: "root", rootBytes: 100, hostBytes: 80, mounts, mountHeadroom: gate.mountHeadroomV1("root", 100, 80, mounts), scopedMountHeadroom: gate.scopedMountHeadroomV1("root", 100, 80, mounts) }));
const shortfalls: unknown[] = [];
for (const serial of [true, false]) for (const started of [0, 1]) for (const laneDevice of ["lane", "home"]) for (const hostBytes of [50, 200]) for (const mounts of [[mount("lane", 10), mount("home", 500)], [mount("lane", 500), mount("home", 500)], [mount("lane", 10), mount("home", 5)], [mount("home", 500)]]) {
  const facts = { laneDevice, homeDevice: "home", hostBytes, neededBytes: 100, started, serial, mounts };
  shortfalls.push({ kind: "lane", facts, result: gate.laneStorageShortfallDeviceV1(facts) ?? null });
  const runtime = { laneDevice, homeDevice: "home", hostBytes, neededBytes: 100, stageActive: started === 1, effectsStarted: !serial, mounts };
  shortfalls.push({ kind: "runtime", facts: runtime, result: gate.runtimeLaneShortfallDeviceV1(runtime) ?? null });
}
const floors = [[100, 50, 10], [50, 50, 10], [49, 50, 60], [49, 50, 49], [0, 0, 0]].map(([available, reserve, confirmed]) => { let confirmedCalls = 0; const result = gate.nativeBuildStorageFloorV1(available, reserve, () => { confirmedCalls++; return confirmed; }); return { available, reserve, confirmed, confirmedCalls, short: result === undefined ? null : { available: confirmed, reserve } }; });
const learnedRows = [undefined, [], [10], [10, 20], [10, 20, 30, 40, 50], [1, 1, 1]];
const learned = learnedRows.flatMap((rows) => [{ bytes: 5, measured: false }, { bytes: 100, measured: true }].map((computed) => ({ computed, rows: rows ?? null, result: gate.learnedBatchBytesV1(computed, rows) })));
const additions = [[["a", "b"], ["a"]], [["a", "b"], []], [[], ["a"]], [["a"], ["a"]]].map(([identities, present]) => { const seen = new Set(present as string[]); const added = [...gate.batchAdditionsV1(new Set(identities as string[]), seen)]; return { identities, present, added, after: [...seen].sort() }; });
const credits = [{ rows: [{ lane: "x", bytes: 10 }, { lane: "x", bytes: 10 }, { lane: "y", bytes: 5 }], present: { x: 15, y: 100 } }, { rows: [{ lane: "x", bytes: 10 }], present: { x: -5 } }, { rows: [], present: {} }, { rows: [{ lane: "z", bytes: 7 }], present: {} }]
  .map((row) => ({ ...row, result: gate.creditPresentBytesV1(row.rows, (r: { lane: string }) => r.lane, (lane: string) => (row.present as Record<string, number>)[lane] ?? 0) }));
const identity = [["pkg", "/o/out/wasm32-wasip2/release/build", "wasm32-wasip2"], ["pkg", "/o/out/release/build", "wasm32-wasip2"]].map(([packageId, outDir, target]) => ({ packageId, outDir, target, result: pass.announcedRunIdentityV1(packageId, outDir, target) }));
const directories = ["path+file:///w/a#a@0.1.0", "registry+https://x#a@1", "path+file:///w/a%20b#a@0.1.0"].map((id) => ({ id, result: run(() => pass.cargoPackageDirectoryV1(id)) }));
const reclaim = (() => { const messages = [{ package_id: "p1", target: { name: "t", kind: ["lib"] }, features: [], filenames: ["/o/wasm32-wasip2/a.rlib", "/o/a.rmeta"] }, { package_id: "p2", target: { name: "u", kind: ["cdylib"] }, features: ["f"], filenames: ["/o/wasm32-wasip2/b.wasm"] }]; const idents = messages.map((m) => pass.announcedUnitIdentityV1(m, "wasm32-wasip2")); return [[], [idents[0]], idents].map((live) => ({ messages, target: "wasm32-wasip2", live, identities: idents, result: pass.reclaimablePassFilesV1(messages, "wasm32-wasip2", new Set(live)) })); })();

const outputs: Record<string, { path: string; value: unknown }> = {
  pass: { path: `${NB}/🧩️component-pass/🧪️tests/🧫️fixtures/🔣️rust-pass.json`, value: {
    recordedFrom: "TypeScript native-build component-pass (🟦️.ts, 🧯️warden-retry, 💾️storage-gate) via components-port-stage-2-oracle.ts",
    passArgs, artifactCases, reusedUnits, jobBudget, cargoCancels, planningCancels, passCancels, replayStages, publishReplay, killedCases,
    storageGates, storageCharges, growDecisions, headrooms, shortfalls, floors, learned, additions, credits, identity, directories, reclaim,
  } },
};
let failed = 0;
for (const [name, { path, value }] of Object.entries(outputs)) {
  const text = JSON.stringify(value, null, 1) + "\n";
  if (check) { const stored = existsSync(path) ? readFileSync(path, "utf8") : ""; if (stored !== text) { failed++; console.error(`DIFFERS ${name}: ${path}`); } else console.log(`same ${name}`); }
  else { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, text); console.log(`wrote ${name}: ${text.length} bytes`); }
}
process.exit(failed ? 1 : 0);
