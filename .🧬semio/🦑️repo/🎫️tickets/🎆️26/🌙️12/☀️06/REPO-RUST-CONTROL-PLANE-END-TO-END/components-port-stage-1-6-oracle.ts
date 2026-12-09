/** 🧪️ Oracle of components port stages 1 and 6: runs the existing TypeScript on generated inputs and writes the language-agnostic vectors the Rust crates read.
 * `repo tools exec bun -- run <this file> [--check]` from the repository root; `--check` compares instead of writing and fails on any difference. */
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";

const ROOT = resolve(process.cwd());
const PL = `${ROOT}/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`;
const check = process.argv.includes("--check");
const sha = (value: string | Uint8Array) => createHash("sha256").update(value).digest("hex");
const H = (seed: string) => sha(seed);
const run = <T>(body: () => T) => { try { return { ok: body() ?? null } as const; } catch (error) { return { error: error instanceof Error ? error.message : String(error) } as const; } };
const arun = async <T>(body: () => Promise<T>) => { try { return { ok: (await body()) ?? null } as const; } catch (error) { return { error: error instanceof Error ? (error.name === "AbortError" ? "aborted" : error.message) : String(error) } as const; } };

const contract = await import(`${PL}/🖨️describe/🛠️emitter/📋️contract/🟦️.ts`);
const freshness = await import(`${PL}/🖨️describe/🛠️emitter/🌡️freshness/🟦️.ts`);
const prerequisite = await import(`${PL}/🖨️describe/🛠️emitter/🥾️prerequisite/🟦️.ts`);
const handoff = await import(`${PL}/🖨️describe/🛠️emitter/🤝️release-handoff/🟦️.ts`);
const sealed = await import(`${PL}/🖨️describe/🛠️emitter/🔏️sealed/🟦️.ts`);
const stage = await import(`${PL}/🖨️describe/🧩️component-stage/🟦️.ts`);
const planModule = await import(`${PL}/🏗️build/🧩️driver-stages/📸️plan/🟦️.ts`);
const closure = await import(`${PL}/🏗️build/🧩️driver-stages/📸️plan/🧭️closure/🟦️.ts`);
const authority = await import(`${PL}/🏗️build/🧩️driver-stages/📸️plan/🧭️authority/🟦️.ts`);
const completion = await import(`${PL}/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/🟦️.ts`);
const driverContract = await import(`${PL}/🏗️build/🧩️driver-stages/📋️contract/🟦️.ts`);
const cargo = await import(`${ROOT}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts`);
const receipt = await import(`${PL}/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts`);
const checkoutSchema = JSON.parse(readFileSync(`${ROOT}/🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json`, "utf8")).definitions.Protocol.const;
const profileSchema = JSON.parse(readFileSync(`${ROOT}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json`, "utf8"));
const featureUnification = JSON.parse(readFileSync(`${ROOT}/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️.json`, "utf8")).definitions.Policy.const.featureUnification;
void profileSchema;

const outputs: Record<string, { path: string; value: unknown }> = {};
const emit = (name: string, path: string, value: unknown) => { outputs[name] = { path, value }; };

//#region 🛠️ emitter
const digestA = H("a"), digestB = H("b"), digestC = H("c");
const pin = (over: Record<string, unknown> = {}) => ({ version: 1, mode: "prototype", platform: "darwin", binarySha256: digestA, receiptSha256: digestB, indexSha256: digestC, ...over });
const intents: unknown[] = [
  { version: 1, mode: "prototype", platform: "darwin" }, { version: 1, mode: "release", platform: "linux" }, { version: 1, mode: "release", platform: "win32" },
  { version: 2, mode: "release", platform: "linux" }, { version: 1, mode: "debug", platform: "linux" }, { version: 1, mode: "release", platform: "freebsd" },
  { version: 1, mode: "release" }, { version: 1, mode: "release", platform: "linux", extra: true }, null, [], "release", 1, {},
];
const pins: unknown[] = [
  pin(), pin({ platform: "linux" }), pin({ platform: "win32" }), pin({ mode: "release" }), pin({ binarySha256: digestA.toUpperCase() }), pin({ binarySha256: digestA.slice(1) }),
  pin({ receiptSha256: digestB + "\n" }), pin({ indexSha256: 7 }), { ...pin(), extra: 1 }, (({ indexSha256, ...rest }) => rest)(pin()), pin({ version: 2 }), pin({ platform: "sunos" }), null, "x",
];
const pinArguments: [string, unknown, unknown][] = [
  [`${digestA}:${digestB}:${digestC}`, "prototype", "darwin"], [`${digestA}:${digestB}:${digestC}`, "prototype", "win32"], [`${digestA}:${digestB}`, "prototype", "darwin"],
  [`${digestA}:${digestB}:${digestC}:${digestC}`, "prototype", "darwin"], [`${digestA}:${digestB}:${digestC}`, "release", "darwin"], [`${digestA}:${digestB}:${digestC}`, "prototype", "plan9"],
  [`a:b:c`, "prototype", "linux"], ["", "prototype", "linux"], [`${digestA}::${digestC}`, "prototype", "linux"],
];
const bindings: [unknown, { mode: string; componentSha256: string; semanticSha256: string }][] = (() => {
  const good = { version: 1, componentSha256: digestA, semanticSha256: digestB, emitter: pin() };
  const actual = { mode: "prototype", componentSha256: digestA, semanticSha256: digestB };
  return [[good, actual], [good, { ...actual, mode: "release" }], [good, { ...actual, componentSha256: digestC }], [good, { ...actual, semanticSha256: digestC }], [{ ...good, extra: 1 }, actual], [{ ...good, emitter: pin({ mode: "release" }) }, actual], [{ ...good, version: 2 }, actual], [null, actual]];
})();
const limitsProbe = contract.descriptorEmitterRequestV1("/p", { version: 1, mode: "release", platform: "linux" });
const limits = { maximumFiles: limitsProbe.maximumFiles, maximumBytes: limitsProbe.maximumBytes };
const roots = ["/p", "/p/", "/p/../q", "relative/p", "/p//q", "/", "/" + "x".repeat(130), "/" + "x".repeat(140), "/" + "🦀".repeat(30), "/" + "🦀".repeat(40), "/a/./b"];
const requestIntents = [{ version: 1, mode: "prototype", platform: "darwin" }, { version: 1, mode: "release", platform: "win32" }, { version: 1, mode: "bad", platform: "linux" }];
const pinnedRoots = ["/p", "/" + "y".repeat(100), "/" + "y".repeat(140), "/" + "y".repeat(150), "/" + "🦀".repeat(50), "relative"];
const capabilities = ['{"version":1,"prepareActor":true}', '{"prepareActor":true,"version":1}', '{"version":1.0,"prepareActor":true}', '{"version":1,"prepareActor":false}', '{"version":1}', '{"version":1,"prepareActor":true,"extra":1}', "", "not json", "[]", "null", '{"version":2,"prepareActor":true}'];
const recordedPaths: [string, string, string | null][] = (() => {
  const snapshot = (base: string, id: string, tail: string) => `${base}/${checkoutSchema.directory}/${id}${tail}`;
  const id = "0123456789ab";
  return [
    ["/w", "/w/a/b.rs", null], ["/w", "/other/a/b.rs", null], ["/w", "/other/a/b.rs", "/other"], ["/w", "/other/a/b.rs", "/w"], ["/w", "/other/.cache/x", "/other"], ["/w", "/other", "/other"],
    ["/w", "/elsewhere/a", "/other"], ["/w", snapshot("/state", id, "/a/b.rs"), null], ["/w", snapshot("/state", id, ""), null], ["/w", snapshot("/state", id, "/"), null],
    ["/w", snapshot("/state", id.slice(1), "/a"), null], ["/w", snapshot("/state", id.toUpperCase(), "/a"), null], ["/w", "/w/" + checkoutSchema.directory + "/" + id + "/z", null],
    ["/w", snapshot("/s/x", id, "/p/q"), "/o"], ["/w", "/state/c/0123456789abc/a", null], ["/w", "/state/c/" + id + "x/a", null], ["/w", "/a/c/" + id + "/b/c/" + id + "/d", null],
    ["/w", "relative/x", "/o"], ["/w", "/o/dir/../x", "/o"], ["/w", "/o/x/", "/o"], ["/w/", "/o/x", "/o"],
  ];
})();
const tmp = (name: string) => mkdtempSync(join(tmpdir(), name));
type StaleInput = { path: string; kind?: string; recorded: string | null; disk: string | null; hashOverride?: string | number; indexOverride?: unknown };
const staleCases: { name: string; inputs: StaleInput[]; strings?: unknown[]; origin?: string | null; malformed?: string }[] = [
  { name: "all fresh", inputs: [{ path: "{workspace}/a/x.rs", recorded: "one", disk: "one" }, { path: "{workspace}/b.rs", recorded: "two", disk: "two" }] },
  { name: "changed and missing sorted", inputs: [{ path: "{workspace}/z.rs", recorded: "1", disk: "2" }, { path: "{workspace}/a/b.rs", recorded: "1", disk: null }, { path: "{workspace}/a/a.rs", recorded: "1", disk: "1" }] },
  { name: "cache and outside ignored", inputs: [{ path: "{workspace}/.cache/dep.rs", recorded: "1", disk: "2" }, { path: "{outside}/x.rs", recorded: "1", disk: "2" }, { path: "{workspace}/ok.rs", recorded: "1", disk: "1" }] },
  { name: "non files ignored", inputs: [{ path: "{workspace}/dir", kind: "directory", recorded: "1", disk: "2" }, { path: "{workspace}/f.rs", recorded: "1", disk: "1" }] },
  { name: "bad digests ignored", inputs: [{ path: "{workspace}/a.rs", recorded: "1", disk: "2", hashOverride: "xyz" }, { path: "{workspace}/b.rs", recorded: "1", disk: "2", hashOverride: 7 }, { path: "{workspace}/c.rs", recorded: "1", disk: "2", hashOverride: H("1").toUpperCase() }] },
  { name: "relative recorded ignored", inputs: [{ path: "rel/x.rs", recorded: "1", disk: "2" }] },
  { name: "bad index ignored", inputs: [{ path: "{workspace}/a.rs", recorded: "1", disk: "2", indexOverride: 99 }, { path: "{workspace}/b.rs", recorded: "1", disk: "2", indexOverride: "0" }, { path: "{workspace}/c.rs", recorded: "1", disk: "2", indexOverride: -1 }, { path: "{workspace}/d.rs", recorded: "1", disk: "2", indexOverride: 0.5 }] },
  { name: "origin rebased", origin: "{origin}", inputs: [{ path: "{origin}/a/b.rs", recorded: "1", disk: "2" }, { path: "{origin}/.cache/skip.rs", recorded: "1", disk: "2" }, { path: "{origin}/c.rs", recorded: "1", disk: "1" }] },
  { name: "snapshot rebased", inputs: [{ path: "{state}/" + checkoutSchema.directory + "/0123456789ab/a/b.rs", recorded: "1", disk: "2" }, { path: "{state}/" + checkoutSchema.directory + "/0123456789ab/c.rs", recorded: "1", disk: "1" }] },
  { name: "empty receipt", inputs: [] },
  { name: "not a receipt", inputs: [], malformed: "[]" },
  { name: "missing strings", inputs: [], malformed: '{"inputs":[]}' },
  { name: "missing inputs", inputs: [], malformed: '{"strings":[]}' },
  { name: "invalid json", inputs: [], malformed: "{" },
];
const emitterStale: unknown[] = [];
for (const row of staleCases) {
  const workspace = tmp("c16-ws-"), outside = tmp("c16-out-"), origin = tmp("c16-origin-"), state = tmp("c16-state-");
  const real = (text: string) => text.replaceAll("{workspace}", workspace).replaceAll("{outside}", outside).replaceAll("{origin}", origin).replaceAll("{state}", state);
  const strings = row.inputs.map((input) => real(input.path));
  const inputs = row.inputs.map((input, index) => [input.indexOverride ?? index, input.kind ?? "file", input.hashOverride ?? sha(input.recorded ?? "")]);
  for (const input of row.inputs) if (input.disk !== null) { const named = real(input.path), file = isAbsolute(named) ? named : join(workspace, named); mkdirSync(dirname(file), { recursive: true }); writeFileSync(file, input.disk); }
  const body = row.malformed ?? JSON.stringify({ strings, inputs });
  process.chdir(workspace);
  const result = await arun(() => freshness.staleDescriptorEmitterInputsV1(body, workspace, undefined, row.origin === undefined || row.origin === null ? undefined : real(row.origin)));
  emitterStale.push({ name: row.name, ...(row.malformed === undefined ? {} : { malformed: row.malformed }), origin: row.origin ?? null, inputs: row.inputs, result: "ok" in result ? { checked: result.ok.checked, stale: result.ok.stale } : result });
  process.chdir(ROOT);
  for (const dir of [workspace, outside, origin, state]) rmSync(dir, { recursive: true, force: true });
}
const failureSpecs = [
  { message: "plain" }, { message: "outer", cause: { message: "inner" } }, { message: "outer inner", cause: { message: "inner" } }, { message: "a", cause: { value: "text cause" } }, { message: "a", cause: { value: 42 } },
  { message: "agg", aggregate: [{ message: "one" }, { message: "two" }] }, { message: "agg one", aggregate: [{ message: "one" }, { message: "two" }] }, { message: "deep", cause: { message: "l1", cause: { message: "l2", cause: { message: "l3", cause: { message: "l4", cause: { message: "l5" } } } } } },
  { value: "just a string" }, { value: null }, { value: 7 }, { message: "agg", aggregate: [{ message: "x", cause: { message: "y" } }, { value: "z" }], cause: { message: "root" } }, { message: "", cause: { message: "empty outer" } },
] as const;
const buildFailure = (spec: any): unknown => spec.value !== undefined ? spec.value : (() => { const options = spec.cause === undefined ? undefined : { cause: buildFailure(spec.cause) }; return spec.aggregate ? new AggregateError(spec.aggregate.map(buildFailure), spec.message, options) : new Error(spec.message, options); })();
const ensureScenarios: any[] = [
  { name: "fresh", inspect: [{ kind: "fresh" }] }, { name: "missing builds", inspect: [{ kind: "missing" }, { kind: "missing" }, { kind: "fresh" }] },
  { name: "stale builds", inspect: [{ kind: "stale", changed: 3, first: "a/b.rs" }, { kind: "stale", changed: 3, first: "a/b.rs" }] },
  { name: "unreadable builds", inspect: [{ kind: "unreadable", reason: "bad index" }, { kind: "unreadable", reason: "bad index" }] },
  { name: "fresh by peer", inspect: [{ kind: "missing" }, { kind: "fresh" }] },
  { name: "build fails", inspect: [{ kind: "missing" }], publishThrows: { message: "cargo failed" } },
  { name: "body fails", inspect: [{ kind: "missing" }, { kind: "missing" }], bodyThrows: { message: "stage failed", cause: { message: "disk full" } } },
  { name: "aggregate fails", inspect: [{ kind: "missing" }], publishThrows: { message: "many", aggregate: [{ message: "one" }, { message: "two" }] } },
  { name: "aborted build", inspect: [{ kind: "missing" }], publishThrows: { message: "stopped" }, aborted: true },
  { name: "string failure", inspect: [{ kind: "missing" }], publishThrows: { value: "raw text" } },
];
const ensureResults: unknown[] = [];
for (const scenario of ensureScenarios) {
  const log: string[] = [], states = [...scenario.inspect];
  const controller = new AbortController(); if (scenario.aborted) controller.abort();
  const result = await arun(() => prerequisite.ensureFreshDescriptorEmitterWithV1({
    async inspect() { log.push("inspect"); return states.length > 1 ? states.shift() : states[0]; },
    async publish(publishing: (body: () => Promise<void>) => Promise<void>) { log.push("build"); if (scenario.publishThrows) throw buildFailure(scenario.publishThrows); await publishing(async () => { log.push("publish"); if (scenario.bodyThrows) throw buildFailure(scenario.bodyThrows); }); },
    async serialize<T>(body: () => Promise<T>) { log.push("serialize"); return body(); },
    report(line: string) { log.push("report:" + line); },
    signal: scenario.aborted ? controller.signal : undefined,
  }));
  ensureResults.push({ ...scenario, result, log });
}
const attemptResults: unknown[] = [];
for (const outcome of ["fresh", "built", "throw"]) {
  const lines: string[] = [];
  const result = await arun(() => prerequisite.reportDescriptorEmitterAttemptV1({ attempt: "attempt-1", mode: "prototype", platform: "linux" }, (line: string) => lines.push(line), async () => { if (outcome === "throw") throw Error("boom"); return outcome; }));
  attemptResults.push({ outcome, result, lines });
}
const releaseRequest = (over: Record<string, unknown> = {}) => ({ version: 1, id: "0123456789abcdef0123456789abcdef", callerSha256: digestA, platform: "darwin", ...over });
const evidence = (over: Record<string, unknown> = {}) => ({ version: 1, mode: "release", platform: "darwin", binarySha256: digestA, receiptSha256: digestB, indexSha256: digestC, ...over });
const replies: [unknown, unknown][] = [
  [{ request: releaseRequest(), evidence: evidence() }, releaseRequest()], [{ request: releaseRequest(), evidence: evidence() }, releaseRequest({ id: "f".repeat(32) })], [{ request: releaseRequest(), evidence: evidence() }, releaseRequest({ callerSha256: digestB })],
  [{ request: releaseRequest(), evidence: evidence({ platform: "linux" }) }, releaseRequest()], [{ request: releaseRequest(), evidence: evidence({ mode: "prototype" }) }, releaseRequest()], [{ request: releaseRequest({ id: "short" }), evidence: evidence() }, releaseRequest()],
  [{ request: releaseRequest(), evidence: evidence(), extra: 1 }, releaseRequest()], [{ request: releaseRequest() }, releaseRequest()], [null, releaseRequest()], [{ request: releaseRequest({ platform: "linux" }), evidence: evidence({ platform: "linux" }) }, releaseRequest({ platform: "linux" })],
];
const artifactRequests: [string, unknown][] = [["/p", releaseRequest()], ["/p", releaseRequest({ platform: "win32" })], ["/p", releaseRequest({ id: "XYZ" })], ["relative", releaseRequest()], ["/p", null], ["/" + "z".repeat(150), releaseRequest()]];
const acceptCases: [number, number, boolean][] = [[0, 75, true], [0, 75, false], [75, 75, true], [75, 75, false], [1, 75, true], [1, 75, false], [3, 3, true]];
const sealedCases = [
  { name: "all match", files: [{ path: "/a", sha256: H("a") }, { path: "/b", sha256: H("b") }], digests: { "/a": H("a"), "/b": H("b") } },
  { name: "drift and absent", files: [{ path: "/a", sha256: H("a") }, { path: "/b", sha256: H("b") }, { path: "/c", sha256: H("c") }], digests: { "/a": H("x"), "/c": H("c") } },
  { name: "empty", files: [], digests: {} },
];
const sealedResults: unknown[] = [];
for (const row of sealedCases) sealedResults.push({ ...row, result: await arun(() => sealed.assertSealedFilesV1(row.files, async (path: string) => (row.digests as Record<string, string>)[path])) });
emit("emitter", `${PL}/🖨️describe/🛠️emitter/🧪️tests/🧫️fixtures/🔣️.json`, {
  recordedFrom: "TypeScript 🖨️describe/🛠️emitter (contract, freshness, prerequisite, release-handoff, sealed) via components-port-stage-1-6-oracle.ts",
  limits,
  intent: intents.map((input) => ({ input, result: run(() => contract.readDescriptorEmitterIntentV1(input)) })),
  pin: pins.map((input) => ({ input, result: run(() => contract.readDescriptorEmitterPinV1(input)) })),
  pinArguments: pinArguments.map(([value, mode, platform]) => ({ value, mode, platform, result: run(() => contract.descriptorEmitterPinArgumentsV1(value, mode, platform)) })),
  binding: bindings.map(([value, actual]) => ({ value, actual, result: run(() => contract.readDescriptorEmitterBindingV1(value, actual)) })),
  request: roots.flatMap((root) => requestIntents.map((intent) => ({ root, intent, result: run(() => contract.descriptorEmitterRequestV1(root, intent)) }))),
  pinnedRequest: pinnedRoots.flatMap((root) => [pin(), pin({ platform: "win32" }), pin({ mode: "release" })].map((value) => ({ root, pin: value, result: run(() => contract.descriptorEmitterPinnedRequestV1(root, value)) }))),
  binaryName: requestIntents.map((intent) => ({ intent, result: run(() => contract.descriptorEmitterBinaryNameV1(intent)) })),
  publicationFiles: requestIntents.map((intent) => ({ intent, result: run(() => contract.descriptorEmitterPublicationFilesV1(intent)) })),
  cargoArguments: ["prototype", "release", "debug", ""].map((mode) => ({ mode, result: run(() => contract.descriptorEmitterCargoArgumentsV1(mode)) })),
  preparedSelection: ["prototype", "release"].flatMap((mode) => [true, false].flatMap((pinned) => ["generation3d", "stdio-xlsx", "raster"].map((variant) => ({ mode, pinned, variant, result: contract.descriptorEmitterPreparedSelectionV1(mode, pinned, variant) ?? null })))),
  capabilities: capabilities.map((stdout) => ({ stdout, result: run(() => contract.requireDescriptorEmitterCapabilitiesV1(stdout)) })),
  checkoutProtocol: { directory: checkoutSchema.directory, idCharacters: checkoutSchema.idCharacters },
  recordedPath: recordedPaths.map(([root, path, origin]) => ({ root, path, origin, result: freshness.descriptorEmitterRecordedPathV1(root, path, origin ?? undefined) })),
  stale: emitterStale,
  rebuildReason: [{ kind: "missing" }, { kind: "stale", changed: 2, first: "x.rs" }, { kind: "unreadable", reason: "gone" }].map((state) => ({ state, result: prerequisite.descriptorEmitterRebuildReasonV1(state) })),
  prerequisiteResource: [["prototype", "darwin"], ["release", "win32"]].map(([mode, platform]) => ({ mode, platform, result: prerequisite.descriptorEmitterPrerequisiteResourceV1({ mode, platform }) })),
  failureDetail: failureSpecs.map((spec) => ({ spec, result: prerequisite.descriptorEmitterFailureDetailV1(buildFailure(spec)), build: prerequisite.descriptorEmitterBuildFailureV1(buildFailure(spec)).message })),
  ensure: ensureResults,
  attempt: attemptResults,
  releaseAccepts: acceptCases.map(([exit, restart, sealedFlag]) => ({ exit, restart, sealed: sealedFlag, result: handoff.descriptorEmitterReleaseJobAcceptsV1(exit, restart, sealedFlag) })),
  releaseReply: replies.map(([value, expected]) => ({ value, expected, result: run(() => handoff.readDescriptorEmitterReleaseReplyV1(value, expected)) })),
  releaseArtifactRequest: artifactRequests.map(([root, value]) => ({ root, value, result: run(() => handoff.descriptorEmitterReleaseArtifactRequestV1(root, value)) })),
  sealed: sealedResults,
});
//#endregion

//#region 🧩 component stage
const savedMode = process.env.SEMIO_BUILD_MODE, savedSymbols = process.env.SEMIO_PLUGIN_SYMBOLS;
const withEnv = <T>(mode: string | undefined, body: () => T): T => { if (mode === undefined) delete process.env.SEMIO_BUILD_MODE; else process.env.SEMIO_BUILD_MODE = mode; try { return body(); } finally { if (savedMode === undefined) delete process.env.SEMIO_BUILD_MODE; else process.env.SEMIO_BUILD_MODE = savedMode; } };
const pinText = `${digestA}:${digestB}:${digestC}`;
const stageTests = `${PL}/🖨️describe/🧪️tests/🧩️component-stage`;
const readJson = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const swap = (args: string[]) => args.map((word) => word === "<pin>" ? pinText : word === "<absolute>" ? "/abs/snapshot" : word);
const describeArgs: string[][] = [
  ["alpha"], ["alpha", "beta-two"], ["--all"], ["--all", "alpha"], ["alpha", "--facet", "browser"], ["--facet", "browser", "alpha"], ["alpha", "--facet", "other"], ["alpha", "--facet"], ["--profile", "release", "alpha"], ["--profile", "prototype", "alpha"], ["--profile", "debug", "alpha"], ["--profile"],
  ["Alpha"], ["alpha_two"], ["-x"], [], ["--facet", "browser", "--profile", "release", "--all"], ["alpha", "--minimum-lane-free", "1024"], ["alpha", "--snapshot-sources"], ["alpha", "--snapshot-root", "relative"],
  ...readJson(`${stageTests}/lane-cases.json`).map((row: { tail: string[] }) => ["alpha", ...row.tail]),
  ...readJson(`${stageTests}/source-cases.json`).map((row: { args: string[] }) => swap(row.args)),
  ...readJson(`${stageTests}/snapshot-cases.json`).map((row: { args: string[] }) => swap(row.args)),
  ...readJson(`${stageTests}/emitter-cases.json`).map((row: { args: string[] }) => swap(row.args)),
];
const describeArgumentCases = describeArgs.flatMap((args) => [undefined, "prototype", "release"].map((mode) => ({ args, mode: mode ?? null, platform: process.platform, result: withEnv(mode, () => run(() => stage.componentsDescribeArgumentsV1([...args]))) })));
const diffPairs: [unknown, unknown, number | null][] = [
  [{ a: 1 }, { a: 1 }, null], [{ a: 1 }, { a: 2 }, null], [{ a: 1 }, { b: 1 }, null], [{ a: { b: [1, 2, 3] } }, { a: { b: [1, 2, 4, 5] } }, null], [[1, 2], [1], null], [{ a: "x".repeat(200) }, { a: "y" }, null], [{ list: [{ id: 1 }, { id: 2 }] }, { list: [{ id: 1 }, { id: 3 }] }, null],
  [{ a: 1, b: 2, c: 3, d: 4 }, { a: 9, b: 9, c: 9, d: 9 }, 2], [null, { a: 1 }, null], [{ a: null }, { a: 0 }, null], [[{ a: 1 }], { 0: { a: 1 } }, null], [{ z: 1, a: 1 }, { z: 2, a: 2 }, null], [{ a: [] }, { a: {} }, null], [{ é: 1, "🦀": 1 }, { é: 2, "🦀": 2 }, null],
  [Object.fromEntries(Array.from({ length: 60 }, (_, index) => ["k" + String(index).padStart(2, "0"), index])), Object.fromEntries(Array.from({ length: 60 }, (_, index) => ["k" + String(index).padStart(2, "0"), index + 1])), null], [{ a: 1.5 }, { a: 1.25 }, null], [{ a: true }, { a: false }, null], [{ a: "s" }, { a: ["s"] }, null],
];
const cargoCases = ["alpha", "semio-hub-x"].flatMap((name) => ["release", "prototype", "debug"].flatMap((profile) => [undefined, "0", "1"].map((symbols) => ({ package: name, profile, symbols: symbols ?? null, result: (() => { if (symbols === undefined) delete process.env.SEMIO_PLUGIN_SYMBOLS; else process.env.SEMIO_PLUGIN_SYMBOLS = symbols; try { return run(() => stage.componentCargoV1(name, profile as never)); } finally { if (savedSymbols === undefined) delete process.env.SEMIO_PLUGIN_SYMBOLS; else process.env.SEMIO_PLUGIN_SYMBOLS = savedSymbols; } })() }))));
const sampleIds = [[], ["a"], ["a", "b", "c", "d", "e", "f", "g"], ["z", "a", "m", "b"], Array.from({ length: 23 }, (_, index) => "p" + String(index * 7 % 23).padStart(2, "0"))];
const sampleCases = sampleIds.flatMap((ids) => [[1, 0], [3, 5], [4, -3], [5, 100], [10, 2], [0, 1]].map(([count, seed]) => ({ ids, count, seed, result: stage.profileIndependenceSampleV1(ids.map((pluginId) => ({ pluginId })) as never, count!, seed!).map((row: { pluginId: string }) => row.pluginId) })));
type SettleScenario = { name: string; mode: string; profile: string; committed: { pack: string; json: string } | null; emission: { pack: string; json: string } };
const sameJson = JSON.stringify({ id: "alpha", rows: [1, 2] }), otherJson = JSON.stringify({ id: "alpha", rows: [1, 3], extra: { a: [1] } });
const settleScenarios: SettleScenario[] = [];
for (const mode of ["verify", "write", "local"]) for (const profile of ["release", "prototype"]) for (const committed of [null, { pack: "P", json: sameJson }, { pack: "Q", json: sameJson }, { pack: "P", json: otherJson }] as const) settleScenarios.push({ name: `${mode} ${profile} ${committed === null ? "none" : committed.pack + committed.json.length}`, mode, profile, committed, emission: { pack: "P", json: sameJson } });
const settleResults: unknown[] = [];
for (const scenario of settleScenarios) {
  const repo = tmp("c16-settle-"), owner = join(repo, "owner"), directory = join(repo, "deliverable");
  mkdirSync(owner, { recursive: true });
  if (scenario.committed) { writeFileSync(join(owner, "🛂️.descriptor.semio"), scenario.committed.pack); writeFileSync(join(owner, "🔣️.json"), scenario.committed.json); }
  const warnings: string[] = [], warn = console.warn; console.warn = (...parts: unknown[]) => { warnings.push(parts.join(" ")); };
  let result: unknown;
  try { result = run(() => stage.settleComponentDescriptorV1(repo, { pluginId: "alpha", ownerRoot: owner } as never, { profile: scenario.profile, directory } as never, { packBytes: Buffer.from(scenario.emission.pack), jsonBytes: Buffer.from(scenario.emission.json) }, scenario.mode as never)); } finally { console.warn = warn; }
  const read = (path: string) => existsSync(path) ? readFileSync(path, "utf8") : null;
  settleResults.push({ ...scenario, result: "ok" in (result as object) ? { ok: (result as { ok: string[] }).ok } : { error: (result as { error: string }).error.replaceAll(repo, "{repo}") }, owner: { pack: read(join(owner, "🛂️.descriptor.semio")), json: read(join(owner, "🔣️.json")) }, local: { pack: read(join(directory, "🛂️.descriptor.semio")), json: read(join(directory, "🔣️.json")) }, warnings: warnings.map((line) => line.replaceAll(repo, "{repo}")), leftovers: readdirSync(owner).filter((name) => name.includes(".describe")) });
  rmSync(repo, { recursive: true, force: true });
}
emit("stage", `${PL}/🖨️describe/🧩️component-stage/🧪️tests/🧫️fixtures/🔣️.json`, {
  recordedFrom: "TypeScript 🖨️describe/🧩️component-stage via components-port-stage-1-6-oracle.ts",
  featureUnification, componentTarget: receipt.COMPONENT_TARGET, profiles: receipt.COMPONENT_PROFILE_POLICIES, shippedProfile: receipt.SHIPPED_COMPONENT_PROFILE,
  describeArguments: describeArgumentCases, diff: diffPairs.map(([committed, emitted, limit]) => ({ committed, emitted, limit, result: limit === null ? stage.canonicalDescriptorDiffV1(committed, emitted) : stage.canonicalDescriptorDiffV1(committed, emitted, limit) })),
  cargo: cargoCases, sample: sampleCases, settle: settleResults,
});
//#endregion

//#region 🏗️ driver stages and plans
const driverTests = `${PL}/🏗️build/🧩️driver-stages/🧪️tests`;
const argumentCases = [...readJson(`${driverTests}/🔣️component-args.json`).map((row: { args: string[] }) => row.args), ["--manifest", "x/Cargo.toml", "--published-emitter", "a:b:c", "--fresh-lane"], ["--manifest"], [], ["--manifest", "", "--fresh-lane"], ["--manifest", "x", "extra"], ["--manifest", "x", "--published-emitter", "p", "extra", "--fresh-lane"], ["manifest", "x"]];
const stagePlans = ["model", "browser", "other", ""].flatMap((facet) => [true, false].map((deployable) => ({ facet, deployable, result: run(() => driverContract.componentStagePlanV1({ version: 1, facet }, deployable)) })));
const describeSupport: unknown[] = [];
for (const value of [{ version: 1, facet: "model" }, { version: 1, facet: "browser" }, { version: 1, facet: "other" }, { version: 2, facet: "model" }, { facet: "model" }]) {
  const calls: string[] = [];
  const result = await arun(() => driverContract.runComponentDescribeV1(value, { support: async () => { calls.push("support"); }, prepare: async () => { calls.push("prepare"); }, build: async () => { calls.push("build"); return "built"; } }));
  describeSupport.push({ value, result, calls });
}
const retainedGrid: unknown[] = [];
for (const retained of [true, false]) for (const emitter of [true, false]) for (const mode of ["release", "prototype"]) for (const facet of ["model", "browser"]) for (const emitterHeld of [true, false]) for (const emitterPin of [true, false]) { const input = { retained, emitter, mode, facet, emitterHeld, emitterPin }; retainedGrid.push({ input, result: run(() => authority.requireRetainedComponentBuildV1(input)) }); }
const completionGrid = ["sourcing", "raster"].flatMap((variant) => [[1, 1, 0, 0], [2, 1, 0, 0], [1, 2, 0, 0], [1, 1, 1, 0], [1, 1, 0, 1], [0, 0, 0, 0]].map(([passes, packages, jobs, dependencies]) => ({ variant, passes, packages, jobs, dependencies, result: completion.preparedBrowserCompletionEnabledV1(variant, passes!, packages!, jobs!, dependencies!) })));

const manifest = (name: string, id: string, extra = "", kind = "plugin") => `[package]\nname = "${name}"\nversion = "0.1.0"\n${extra}\n[package.metadata.component]\npackage = "semio:${id}"\n[package.metadata.semio]\ncomponent-kind = "${kind}"\n`;
const policyFile = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json";
const fixtureRepos: { name: string; files: Record<string, string> }[] = [
  { name: "single workspace", files: { "Cargo.toml": '[workspace]\nmembers=["a","b"]\n', "a/Cargo.toml": manifest("alpha-component", "alpha"), "b/Cargo.toml": manifest("beta-component", "beta", "", "extension"), "c/Cargo.toml": '[package]\nname="not-a-component"\nversion="0.1.0"\n' } },
  { name: "two workspaces size order", files: { "w1/Cargo.toml": "[workspace]\n", "w1/a/Cargo.toml": manifest("one-a", "one-a"), "w2/Cargo.toml": "[workspace]\n", "w2/a/Cargo.toml": manifest("two-a", "two-a"), "w2/b/Cargo.toml": manifest("two-b", "two-b"), "w2/c/Cargo.toml": manifest("two-c", "two-c"), "w3/Cargo.toml": "[workspace]\n", "w3/x/Cargo.toml": manifest("three-x", "three-x") } },
  { name: "explicit workspace key", files: { "root/Cargo.toml": "[workspace]\n", "elsewhere/Cargo.toml": '[workspace]\nmembers=["m"]\n', "elsewhere/m/Cargo.toml": manifest("member", "member", 'workspace = "../"'), "root/n/Cargo.toml": manifest("nested", "nested") } },
  { name: "standalone and nested workspace", files: { "solo/Cargo.toml": manifest("solo", "solo"), "outer/Cargo.toml": "[workspace]\n", "outer/inner/Cargo.toml": "[workspace]\n", "outer/inner/k/Cargo.toml": manifest("inner-k", "inner-k"), "outer/o/Cargo.toml": manifest("outer-o", "outer-o") } },
  { name: "lean policy names", files: { "Cargo.toml": "[workspace]\n", "a/Cargo.toml": manifest("semio-hub-bim-component", "bim"), "b/Cargo.toml": manifest("semio-hub-other-component", "other"), "c/Cargo.toml": manifest("semio-hub-draw-component", "draw"), "d/Cargo.toml": manifest("plain-component", "plain") } },
  { name: "skipped directories", files: { "Cargo.toml": "[workspace]\n", "a/Cargo.toml": manifest("kept", "kept"), "target/x/Cargo.toml": manifest("skipped-target", "skipped-target"), "node_modules/y/Cargo.toml": manifest("skipped-modules", "skipped-modules"), "temp/z/Cargo.toml": manifest("skipped-temp", "skipped-temp"), ".🧬semio/w/Cargo.toml": manifest("skipped-semio", "skipped-semio") } },
  { name: "no components", files: { "Cargo.toml": "[workspace]\n", "a/Cargo.toml": '[package]\nname="plain"\nversion="0.1.0"\n' } },
];
const idSets = (ids: string[]): (string[] | null)[] => [null, [], ids.slice(0, 1), ids.slice(0, 2), ids, [...ids, "missing"], ["missing"]];
const placeholder = (text: string, root: string) => text.replaceAll(root, "{root}");
const planJson = (plan: unknown, root: string) => JSON.parse(placeholder(JSON.stringify(plan), root));
const withRepo = (files: Record<string, string>, body: (root: string) => unknown) => { const root = tmp("c16-repo-"); try { for (const [path, text] of Object.entries({ [policyFile]: JSON.stringify({ generatedDirectories: ["target", "node_modules", "dist"] }), ...files })) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); } return body(root); } finally { rmSync(root, { recursive: true, force: true }); } };
const discoveries = fixtureRepos.map((repo) => ({ name: repo.name, files: repo.files, workspaces: withRepo(repo.files, (root) => planJson(cargo.componentWorkspacesV1(root), root)) as { pluginIds: Record<string, string> }[] }));
const planCases: unknown[] = [];
for (const repo of fixtureRepos) {
  const found = (discoveries.find((row) => row.name === repo.name)!.workspaces as { pluginIds: Record<string, string> }[]).flatMap((workspace) => Object.values(workspace.pluginIds));
  for (const mode of ["prototype", "release"]) for (const ids of idSets(found)) planCases.push({ repo: repo.name, mode, ids, result: withRepo(repo.files, (root) => { const out = run(() => cargo.componentPassPlanV1(root, ids === null ? undefined : new Set(ids), mode)); return "ok" in out ? { ok: planJson(out.ok, root) } : { error: placeholder(out.error, root) }; }) });
}
const nativeContract = await import(`${ROOT}/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/📋️contract/🟦️.ts`);
const admitPass = (over: Record<string, unknown> = {}) => ({ id: "p-00", manifest: "/w/Cargo.toml", packages: [{ name: "a", manifest: "/w/a/Cargo.toml" }], target: "wasm32-wasip2", profile: "release", ...over });
const admitPlans: unknown[] = [
  { version: 1, passes: [] }, { version: 1, passes: [admitPass()] }, { version: 1, passes: [admitPass({ id: "bad id" })] }, { version: 1, passes: [admitPass({ id: "x".repeat(129) })] }, { version: 1, passes: [admitPass({ manifest: "rel/Cargo.toml" })] },
  { version: 1, passes: [admitPass({ packages: [] })] }, { version: 1, passes: [admitPass({ packages: [{ name: "a b", manifest: "/w/a" }] })] }, { version: 1, passes: [admitPass({ packages: [{ name: "a", manifest: "rel" }] })] },
  { version: 1, passes: [admitPass({ target: "x y" })] }, { version: 1, passes: [admitPass({ profile: "debug" })] }, { version: 1, passes: [admitPass(), admitPass()] },
  { version: 1, passes: [admitPass({ packages: [{ name: "a", manifest: "/w/a" }, { name: "a", manifest: "/w/b" }] })] }, { version: 2, passes: [admitPass()] }, { passes: [admitPass()] }, { version: 1, passes: [admitPass()], extra: 1 }, { version: 1, passes: [admitPass({ extra: 1 })] },
  { version: 1, passes: [admitPass({ id: "a" }), admitPass({ id: "b", manifest: "/w2/Cargo.toml" })] },
];
const admitCases = admitPlans.map((plan) => ({ plan, result: run(() => nativeContract.admitNativeBuildPlanV1(plan)) }));
const primaryGroups = (members: string[], over: Record<string, unknown> = {}) => [{ workspace: "Cargo.toml", mode: "release", lean: true, members, ...over }];
const groupRepo = { "Cargo.toml": "[workspace]\n", "a/Cargo.toml": manifest("g-a", "g-a"), "b/Cargo.toml": manifest("g-b", "g-b"), "c/Cargo.toml": manifest("g-c", "g-c"), "d/Cargo.toml": manifest("semio-hub-bim-component", "bim") };
const groupCases: unknown[] = [];
for (const groups of [primaryGroups(["g-a"]), primaryGroups(["g-a", "g-b"]), primaryGroups(["g-a"], { mode: "prototype", lean: false }), primaryGroups(["missing"]), primaryGroups(["g-a", "g-a"]), [...primaryGroups(["g-a"]), ...primaryGroups(["g-a"])], primaryGroups(["g-a"], { workspace: "else/Cargo.toml" }), primaryGroups(["g-a"], { lean: false }), primaryGroups(["semio-hub-bim-component"], { mode: "prototype", lean: true }), [...primaryGroups(["g-a"]), ...primaryGroups(["g-b", "g-c"], { mode: "release" })]])
  for (const complete of [true, false]) for (const mode of ["release", "prototype"]) for (const ids of [null, ["g-a"], ["g-b", "g-c"]]) groupCases.push({ groups, inventoryComplete: complete, mode, ids, result: withRepo(groupRepo, (root) => { const workspaces = cargo.componentWorkspacesV1(root); const out = run(() => cargo.componentPassPlanV1(root, ids === null ? undefined : new Set(ids), mode, complete ? undefined : workspaces, groups, complete)); return "ok" in out ? { ok: planJson(out.ok, root) } : { error: placeholder(out.error, root) }; }) });
const snapshotCases: unknown[] = [];
{
  const policy = JSON.stringify({ generatedDirectories: [] }), good = manifest("guest-cut", "gis"), old = manifest("guest-before", "old");
  const scenarios = [
    { name: "same", live: { "guest/Cargo.toml": good }, cut: { "guest/Cargo.toml": good }, ids: ["gis"] }, { name: "live differs", live: { "guest/Cargo.toml": old }, cut: { "guest/Cargo.toml": good }, ids: ["gis"] },
    { name: "unknown in cut", live: { "guest/Cargo.toml": good }, cut: { "guest/Cargo.toml": good }, ids: ["old"] }, { name: "all", live: { "guest/Cargo.toml": good }, cut: { "guest/Cargo.toml": good }, ids: null },
    { name: "two workspaces", live: { "guest/Cargo.toml": good, "two/Cargo.toml": manifest("two-x", "two"), "x/Cargo.toml": "[workspace]\n" }, cut: { "guest/Cargo.toml": good, "two/Cargo.toml": manifest("two-x", "two"), "x/Cargo.toml": "[workspace]\n" }, ids: ["gis", "two"] },
  ];
  for (const scenario of scenarios) for (const mode of ["prototype", "release"]) {
    const box = tmp("c16-snap-"), live = join(box, "live"), cut = join(box, "cut");
    try {
      for (const [root, files] of [[live, scenario.live], [cut, scenario.cut]] as const) for (const [path, text] of Object.entries({ "Cargo.toml": '[workspace]\nmembers=["guest"]\n', [policyFile]: policy, ...files })) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); }
      const out = run(() => planModule.componentSnapshotPlanV1(live, cut, scenario.ids === null ? undefined as never : new Set(scenario.ids), mode as never));
      snapshotCases.push({ name: scenario.name, mode, ids: scenario.ids, live: scenario.live, cut: scenario.cut, result: "ok" in out ? { ok: JSON.parse(JSON.stringify(out.ok).replaceAll(live, "{live}").replaceAll(cut, "{cut}")) } : { error: out.error.replaceAll(box, "{box}") } });
    } finally { rmSync(box, { recursive: true, force: true }); }
  }
}
const selectionTable = (plans: Record<string, unknown>) => (ids: ReadonlySet<string>) => plans[[...ids].sort().join(",")] as never;
const pass = (id: string, manifestPath: string, names: string[]) => ({ id, manifest: manifestPath, packages: names.map((name) => ({ name, manifest: `/${name}/Cargo.toml` })), target: "wasm32-wasip2", profile: "release" });
const independentScenarios = [
  { name: "two singles", ids: ["a", "b"], plans: { "a,b": { passes: [pass("p0", "/w", ["a"]), pass("p1", "/w", ["b"])] }, a: { passes: [pass("p0", "/w", ["a"])] }, b: { passes: [pass("p1", "/w", ["b"])] } } },
  { name: "one pass two packages", ids: ["a", "b"], plans: { "a,b": { passes: [pass("p0", "/w", ["a", "b"])] }, a: { passes: [pass("p0", "/w", ["a"])] }, b: { passes: [pass("p0", "/w", ["b"])] } } },
  { name: "empty ids", ids: [], plans: { "": { passes: [] } } },
  { name: "jobs make it dependent", ids: ["a"], plans: { a: { passes: [pass("p0", "/w", ["a"])], jobs: [{ id: "j" }] } } },
  { name: "stage after", ids: ["a"], plans: { a: { passes: [pass("p0", "/w", ["a"])], stageAfter: { describe: ["job:x"] } } } },
  { name: "stage after empty rows", ids: ["a"], plans: { a: { passes: [pass("p0", "/w", ["a"])], stageAfter: { describe: [] }, jobs: [] } } },
  { name: "singleton with two passes", ids: ["a", "b"], plans: { "a,b": { passes: [pass("p0", "/w", ["a"]), pass("p1", "/w", ["b"])] }, a: { passes: [pass("p0", "/w", ["a"]), pass("p1", "/w", ["x"])] }, b: { passes: [pass("p1", "/w", ["b"])] } } },
  { name: "duplicate singleton plan", ids: ["a", "b"], plans: { "a,b": { passes: [pass("p0", "/w", ["a"]), pass("p0", "/w", ["a"])] }, a: { passes: [pass("p0", "/w", ["a"])] }, b: { passes: [pass("p0", "/w", ["a"])] } } },
  { name: "singleton differs from full", ids: ["a", "b"], plans: { "a,b": { passes: [pass("p0", "/w", ["a"]), pass("p1", "/w", ["b"])] }, a: { passes: [pass("p0", "/w", ["a"])] }, b: { passes: [pass("p9", "/w", ["b"])] } } },
  { name: "incomplete", ids: ["a", "b"], plans: { "a,b": { passes: [pass("p0", "/w", ["a"])] }, a: { passes: [pass("p0", "/w", ["a"])] }, b: { passes: [pass("p0", "/w", ["a"])] } } },
  { name: "order follows full plan", ids: ["a", "b", "c"], plans: { "a,b,c": { passes: [pass("p1", "/w", ["c"]), pass("p0", "/w", ["a", "b"])] }, a: { passes: [pass("p0", "/w", ["a"])] }, b: { passes: [pass("p0", "/w", ["b"])] }, c: { passes: [pass("p1", "/w", ["c"])] } } },
];
const independentCases = independentScenarios.map((scenario) => ({ ...scenario, result: run(() => planModule.independentComponentSelectionsV1(new Set(scenario.ids), selectionTable(scenario.plans)).map((set: ReadonlySet<string>) => [...set])) }));
const planShape = (passes: string[], extra: Record<string, unknown> = {}) => ({ passes: passes.map((manifest) => ({ manifest })), ...extra });
const scopeCases = [
  { name: "no ids", repoRoot: "/r", ids: [], live: planShape(["/r/a/Cargo.toml"]), staged: planShape([]), extra: ["x/Cargo.toml"] },
  { name: "staged missing", repoRoot: "/r", ids: ["a"], live: planShape(["/r/a/Cargo.toml"]), staged: null, extra: [] },
  { name: "scoped", repoRoot: "/r", ids: ["a"], live: planShape(["/r/a/Cargo.toml", "/r/b/Cargo.toml"]), staged: planShape(["/r/a/Cargo.toml"]), extra: ["e/Cargo.toml"] },
  { name: "live empty", repoRoot: "/r", ids: ["a"], live: planShape([]), staged: planShape(["/r/a/Cargo.toml"]), extra: [] },
  { name: "staged has jobs", repoRoot: "/r", ids: ["a"], live: planShape(["/r/a/Cargo.toml"]), staged: planShape(["/r/a/Cargo.toml"], { jobs: [{}] }), extra: [] },
  { name: "live stage after", repoRoot: "/r", ids: ["a"], live: planShape(["/r/a/Cargo.toml"], { stageAfter: { x: ["job:y"] } }), staged: planShape(["/r/a/Cargo.toml"]), extra: [] },
  { name: "outside root", repoRoot: "/r", ids: ["a"], live: planShape(["/other/a/Cargo.toml"]), staged: planShape(["/r/a/Cargo.toml"]), extra: [] },
].map((row) => ({ ...row, result: closure.componentSnapshotLockScopeV1({ repoRoot: row.repoRoot, pluginIds: new Set(row.ids), livePlan: row.live, stagedPlan: row.staged ?? undefined, extraManifests: row.extra }) }));
const startCases: unknown[] = [];
const startBase = { repoRoot: "/live", authoritySourceRoot: "/live", mode: "prototype", facet: "browser", retainedClaim: false, retainedEmitter: false, emitterHeld: false, emitterPin: false };
const startVariants: Record<string, unknown>[] = [
  {}, { snapshotSources: true }, { snapshotSources: "/snap/c/abc" }, { snapshotSources: "/snap/c/abc", managed: false }, { authoritySourceRoot: "/snap/c/abc" }, { authoritySourceRoot: "/snap/c/abc", snapshotSources: "/snap/c/abc" }, { authoritySourceRoot: "/snap/c/abc", snapshotSources: "/snap/c/other" },
  { cutSourceRoot: "/cut" }, { cutSourceRoot: "/cut", snapshotSources: "/cut" }, { cutSourceRoot: "/cut", snapshotSources: true }, { retainedClaim: true, cutSourceRoot: "/cut", mode: "release", facet: "model", retainedEmitter: true }, { retainedClaim: true, cutSourceRoot: "/cut", snapshotSources: "/cut", mode: "release", facet: "model", retainedEmitter: true },
  { retainedClaim: true, cutSourceRoot: "/cut", snapshotSources: "/other", mode: "release", facet: "model", retainedEmitter: true }, { retainedClaim: true, mode: "prototype", facet: "model", retainedEmitter: true }, { retainedEmitter: true }, { authoritySourceRoot: "/snap/c/abc", cutSourceRoot: "/cut" },
  { retainedClaim: true, cutSourceRoot: "/cut", snapshotSources: true, mode: "release", facet: "model", retainedEmitter: true },
];
for (const variant of startVariants) { const { managed = true, ...rest } = variant as { managed?: boolean }; const input = { ...startBase, ...rest }; startCases.push({ input, managed, result: run(() => ({ ...closure.componentClosureStartV1({ ...input, managed: () => managed } as never) })) }); }
const runCases = [
  { repoRoot: "/live", authoritySourceRoot: "/live", mode: "prototype", sourceRoot: "/live", retainedClaim: false, plan: planShape(["/m"]) }, { repoRoot: "/live", authoritySourceRoot: "/live", mode: "release", sourceRoot: "/snap/c/abc", retainedClaim: false, plan: planShape(["/m"]) },
  { repoRoot: "/live", authoritySourceRoot: "/snap/c/abc", mode: "release", sourceRoot: "/snap/c/abc", retainedClaim: false, snapshotSources: "/snap/c/abc", plan: planShape(["/m"]) }, { repoRoot: "/live", authoritySourceRoot: "/live", mode: "prototype", sourceRoot: "/live", retainedClaim: false, snapshotSources: true, plan: planShape(["/m"]) },
  { repoRoot: "/live", authoritySourceRoot: "/live", mode: "release", sourceRoot: "/cut", retainedClaim: true, plan: planShape(["/m"]) }, { repoRoot: "/live", authoritySourceRoot: "/live", mode: "release", sourceRoot: "/cut", retainedClaim: true, plan: planShape(["/m"], { jobs: [{}] }) },
  { repoRoot: "/live", authoritySourceRoot: "/live", mode: "release", sourceRoot: "/cut", retainedClaim: true, plan: planShape(["/m"], { stageAfter: { a: ["b"] } }) }, { repoRoot: "/live", authoritySourceRoot: "/live", mode: "release", sourceRoot: "/cut", retainedClaim: false, plan: planShape(["/m"], { jobs: [{}] }) },
].map((input) => ({ input, result: run(() => ({ ...closure.componentClosureRunV1(input as never) })) }));
const planSources = [[false, "/live", "/live"], [true, "/live", "/live"], [false, "/live", "/snap"], [true, "/live", "/snap"]].map(([authorityFlag, repoRoot, sourceRoot]) => ({ authority: authorityFlag, repoRoot, sourceRoot, result: closure.componentClosurePlanSourceV1({ authority: authorityFlag as boolean, repoRoot: repoRoot as string, sourceRoot: sourceRoot as string }) }));
const iterateCases = [[true, "prototype"], [true, "release"], [false, "prototype"], [false, "release"]].map(([sameCheckout, buildMode]) => ({ sameCheckout, buildMode, result: run(() => closure.requireIterateComponentOriginalV1({ sameCheckout: sameCheckout as boolean, buildMode: buildMode as string })) }));
const summaries = { describe: closure.componentsDescribeSummaryV1(3, "release", "/r/report.json"), iterate: closure.iteratedComponentSummaryV1("draw", "/r/report.json") };

//#region real plugins
const realWorkspaces = withEnv(undefined, () => cargo.componentWorkspacesV1(ROOT)) as { manifest: string; packages: string[]; manifests: Record<string, string>; pluginIds: Record<string, string> }[];
const componentManifests = new Set(realWorkspaces.flatMap((workspace) => Object.values(workspace.manifests)));
const realFiles: Record<string, string> = {};
for (const manifestPath of componentManifests) realFiles[relative(ROOT, manifestPath)] = readFileSync(manifestPath, "utf8");
for (const workspace of realWorkspaces) { const key = relative(ROOT, workspace.manifest); if (!(key in realFiles)) realFiles[key] = "[workspace]\n"; }
const realPolicy = JSON.parse(readFileSync(join(ROOT, policyFile), "utf8"));
const realFixture = { ...realFiles, [policyFile]: JSON.stringify({ generatedDirectories: realPolicy.generatedDirectories }) };
const normalize = (value: unknown, root: string) => planJson(value, root);
const realFromFixture = withRepo(realFixture, (root) => ({ workspaces: normalize(cargo.componentWorkspacesV1(root), root), plans: { release: normalize(cargo.componentPassPlanV1(root, undefined, "release"), root), prototype: normalize(cargo.componentPassPlanV1(root, undefined, "prototype"), root) } })) as { workspaces: unknown; plans: unknown };
const realDirect = { workspaces: normalize(realWorkspaces, ROOT), plans: { release: normalize(cargo.componentPassPlanV1(ROOT, undefined, "release"), ROOT), prototype: normalize(cargo.componentPassPlanV1(ROOT, undefined, "prototype"), ROOT) } };
if (JSON.stringify(realFromFixture) !== JSON.stringify(realDirect)) throw Error("The reduced real-plugin fixture differs from the live repository result");
//#region collation
const baseCollator = new Intl.Collator("en-US", { sensitivity: "base" }), fullCollator = new Intl.Collator("en-US");
const collationText = [...Object.keys(realFiles), ...fixtureRepos.flatMap((repo) => Object.keys(repo.files)), ...Array.from({ length: 95 }, (_, index) => String.fromCharCode(32 + index)), "é", "ü", "ß"].join("");
const collationChars = [...new Set([...collationText])].sort((left, right) => fullCollator.compare(left, right));
const ignorable = collationChars.filter((character) => baseCollator.compare(character, "") === 0), ranked = collationChars.filter((character) => !ignorable.includes(character));
const groups: string[][] = [];
for (const character of ranked) { const last = groups.at(-1); if (last !== undefined && baseCollator.compare(last[0]!, character) === 0) last.push(character); else groups.push([character]); }
emit("collation", `${PL}/🏗️build/🧩️driver-stages/📸️plan/🗺️pass-plan/🧬️schema/🔣️collation.json`, { recordedFrom: `String.prototype.localeCompare of ICU ${process.versions.icu} (${new Intl.Collator().resolvedOptions().locale}) over the characters of the component manifest paths and printable ASCII: groups ascend by primary weight, a group lists its characters by tertiary weight, ignorable characters carry no weight`, groups, ignorable });
const collationPaths = Object.keys(realFiles);
const collationSample = { sorted: [...collationPaths].sort((left, right) => left.localeCompare(right)), reversed: [...collationPaths].sort((left, right) => right.localeCompare(left)) };
//#endregion
const realIds = realWorkspaces.flatMap((workspace) => Object.values(workspace.pluginIds)).sort();
const realSelections = [realIds.slice(0, 1), realIds.slice(0, 5), realIds.filter((_, index) => index % 7 === 0)].map((ids) => withRepo(realFixture, (root) => ({ ids, release: normalize(cargo.componentPassPlanV1(root, new Set(ids), "release"), root), prototype: normalize(cargo.componentPassPlanV1(root, new Set(ids), "prototype"), root) })));
//#endregion

emit("driver", `${PL}/🏗️build/🧩️driver-stages/🧪️tests/🧫️fixtures/🔣️.json`, {
  recordedFrom: "TypeScript 🏗️build/🧩️driver-stages (📋️contract, 📸️plan, 📸️plan/🧭️closure) and ⚡️caching/🦀️cargo componentPassPlanV1 via components-port-stage-1-6-oracle.ts",
  leanPolicy: profileSchema.definitions.PolicyProtocol.const.componentLinks, passTarget: "wasm32-wasip2", featureUnification,
  invocationArguments: argumentCases.map((args: string[]) => ({ args, result: run(() => driverContract.componentInvocationArgumentsV1(args)) })),
  stagePlan: stagePlans, describeSupport, retainedBuild: retainedGrid, browserCompletion: completionGrid,
  discovery: discoveries, admit: admitCases, plans: planCases, primaryGroups: groupCases, snapshotPlans: snapshotCases, independent: independentCases, lockScope: scopeCases,
  closureStart: startCases, closureRun: runCases, closurePlanSource: planSources, iterateOriginal: iterateCases, summaries,
});
emit("driver-real", `${PL}/🏗️build/🧩️driver-stages/🧪️tests/🧫️fixtures/🔣️real.json`, { collationSample, recordedFrom: "TypeScript componentWorkspacesV1 and componentPassPlanV1 over the real plugin and extension manifests (reduced to the component manifests and workspace markers; equality with the live repository checked at generation)", files: realFixture, workspaces: realFromFixture.workspaces, plans: realFromFixture.plans, selections: realSelections, componentCount: realIds.length });
//#endregion

let failed = 0;
for (const [name, { path, value }] of Object.entries(outputs)) {
  const text = JSON.stringify(value, null, 1) + "\n";
  if (check) { const stored = existsSync(path) ? readFileSync(path, "utf8") : ""; if (stored !== text) { failed++; console.error(`DIFFERS ${name}: ${path}`); } else console.log(`same ${name}`); }
  else { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, text); console.log(`wrote ${name}: ${text.length} bytes`); }
}
process.exit(failed ? 1 : 0);
