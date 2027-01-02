import assert from "node:assert/strict";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";
import { browserSuiteIdentityV1 } from "./bim-browser-suite.mjs";
import { publishBimCandidateReceiptV1 } from "./bim-candidate-ledger.ts";
import { readBimReleaseEvidenceFileV1 } from "./bim-candidate-evidence.ts";
import { bimCombinedScheduleIntentV1 } from "./bim-final-source.ts";
import type { IfcScopeRuntimeV1 } from "./bim-ifc-scope-evidence.ts";
import { runBimScopedCandidateProofV1 } from "./bim-scoped-candidate-proof.ts";
import { checkScopedBimRouteResultV1 } from "./bim-scoped-route-proxy.ts";
import { siteModuleRouteV1 } from "./bim-site-route.mjs";

export const scopedRouteFilesV1 = Object.freeze(["bim-scoped-route-browser.ts", "bim-scoped-route-proxy.ts"] as const);
const digest = /^[0-9a-f]{64}$/u;
const sha = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");
type Input = Readonly<{ root: string; sourcePin: string; candidatePin: string; buildPin: string; signal: AbortSignal }>;
type Read = (path: string) => Promise<Uint8Array | undefined>;
type Pointer = Readonly<{ path: string; pin: string }>;

function identity(input: Input, runtime: IfcScopeRuntimeV1) {
  const { sourcePin, candidatePin, buildPin } = input;
  const { sourceCut, componentSha256, releaseSha256 } = runtime;
  const result = { sourcePin, candidatePin, buildPin, sourceCut, componentSha256, releaseSha256 };
  assert.ok(isAbsolute(input.root) && resolve(input.root) === input.root && Object.values(result).every(pin => typeof pin === "string" && digest.test(pin)), "Expected sealed scoped route identity");
  return result;
}

/** 🔑 Addresses scoped route evidence by the candidate, build and exact runtime. */
export function scopedBimRouteCheckpointPathV1(input: Input, runtime: IfcScopeRuntimeV1) {
  return join(input.root, "bim-scoped-route-" + sha(JSON.stringify(identity(input, runtime))).slice(0, 24) + ".json");
}

async function verifiedRouteProof(input: Input, runtime: IfcScopeRuntimeV1, pointer: Pointer, read: Read) {
  const required = async (path: string) => {
    input.signal.throwIfAborted();
    const bytes = await read(path);
    input.signal.throwIfAborted();
    assert.ok(bytes && bytes.length <= 1024 * 1024, "Missing or oversized scope evidence " + basename(path));
    return bytes;
  };
  const decode = (bytes: Uint8Array) => JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  assert.ok(pointer && typeof pointer.path === "string" && resolve(pointer.path) === pointer.path &&
    digest.test(pointer.pin) && basename(pointer.path) === "scoped-route-scoped-proof.json", "Expected scoped route proof pointer");
  const folder = dirname(pointer.path);
  assert.ok(dirname(folder) === input.root && basename(folder).startsWith("acceptance-"), "Scoped route proof is outside its acceptance session");
  const proofBytes = await required(pointer.path);
  assert.equal(sha(proofBytes), pointer.pin, "Scoped route proof differs from its pin");
  const proof = decode(proofBytes);
  assert.equal(proof.schema, "bim-scoped-route-scoped-proof/v1");
  for (const [field, expected] of Object.entries(identity(input, runtime))) assert.equal(proof[field], expected, "Scoped route runtime differs");

  const [suiteBytes, browserBytes, candidateBytes, standard, inputs] = await Promise.all([
    required(join(folder, "pages-browser-suite.json")),
    required(join(folder, "scoped-route", "scoped-route-result.json")),
    required(join(folder, "candidate.json")),
    browserSuiteIdentityV1({ signal: input.signal, profile: "standard" }),
    Promise.all(scopedRouteFilesV1.map(async path => {
      const bytes = await required(join(import.meta.dirname, path));
      return { path, size: bytes.length, sha256: sha(bytes) };
    })),
  ]);
  assert.equal(sha(suiteBytes), proof.scopeInputsSha256);
  assert.equal(sha(browserBytes), proof.browserResultSha256);
  const suite = { version: 1, files: [...standard.manifest.files, ...inputs] };
  assert.deepEqual(decode(suiteBytes), suite, "Scoped route suite differs from authored inputs");
  assert.deepEqual(proof.inputs, suite.files);
  const candidate = decode(candidateBytes);
  assert.equal(candidate.receiptSha256, input.candidatePin);
  assert.ok(typeof candidate.release === "string" && sha(candidate.release) === runtime.releaseSha256, "Scoped route package has a different release");
  const browser = decode(browserBytes);
  assert.equal(browser.component, runtime.componentSha256);
  assert.deepEqual(browser.results, proof.results);
  const result = checkScopedBimRouteResultV1(browser.results);
  assert.equal(result.packageRoute, siteModuleRouteV1(JSON.parse(candidate.release)), "Scoped proof used a different plugin tree");
}

/** 📖 Verifies the scope against the same runtime as the full candidate browser proof. */
export async function verifyScopedRouteCheckpointV1(input: Input, read: Read, { expectedRuntime }: { expectedRuntime: IfcScopeRuntimeV1 }) {
  const path = scopedBimRouteCheckpointPathV1(input, expectedRuntime);
  input.signal.throwIfAborted();
  const bytes = await read(path);
  input.signal.throwIfAborted();
  assert.ok(bytes && bytes.length <= 4096, "Missing scoped route checkpoint");
  const record = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  assert.equal(record.schema, "bim-scoped-route-checkpoint/v1");
  assert.deepEqual(record.identity, identity(input, expectedRuntime));
  await verifiedRouteProof(input, expectedRuntime, record.proof, read);
  return { path, pin: sha(bytes) };
}

/** 📮 Publishes route evidence only after verifying the archived browser session. */
export async function publishScopedRouteCheckpointV1(input: Input, runtime: IfcScopeRuntimeV1, proof: Pointer, read: Read) {
  const path = scopedBimRouteCheckpointPathV1(input, runtime);
  await verifiedRouteProof(input, runtime, proof, read);
  try {
    const pin = await publishBimCandidateReceiptV1(path, { schema: "bim-scoped-route-checkpoint/v1", identity: identity(input, runtime), proof }, input.signal);
    return { path, pin };
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    return verifyScopedRouteCheckpointV1(input, read, { expectedRuntime: runtime });
  }
}

/** 🧪 Runs and archives a real browser proof for the explicitly selected combined candidate. */
export async function scopedBimRouteProofV1(sourcePin: string, candidatePin: string, signal: AbortSignal) {
  const proof = await runBimScopedCandidateProofV1(sourcePin, candidatePin, signal, {
    name: "scoped-route", files: scopedRouteFilesV1, checkResults: checkScopedBimRouteResultV1,
  }, { sourceIntent: bimCombinedScheduleIntentV1 });
  const read = (path: string) => readBimReleaseEvidenceFileV1(path, signal);
  const bytes = await read(proof.path);
  assert.ok(bytes && sha(bytes) === proof.pin);
  const { buildPin, sourceCut, componentSha256, releaseSha256 } = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  return publishScopedRouteCheckpointV1(
    { root: dirname(proof.folder), sourcePin, candidatePin, buildPin, signal },
    { sourceCut, componentSha256, releaseSha256 }, { path: proof.path, pin: proof.pin }, read,
  );
}

if (import.meta.main) {
  const [source, candidate, ...extra] = process.argv.slice(2);
  assert.ok(source && candidate && extra.length === 0, "Provide exact source and candidate pins");
  const controller = new AbortController();
  const stop = () => controller.abort(new Error("Scoped route acceptance stopped"));
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  try {
    console.log(JSON.stringify(await scopedBimRouteProofV1(source, candidate, controller.signal)));
  } finally {
    process.off("SIGINT", stop);
    process.off("SIGTERM", stop);
  }
}
