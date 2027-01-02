import assert from "node:assert/strict";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";
import { publishBimCandidateReceiptV1 } from "./bim-candidate-ledger.ts";

const digest = /^[a-f0-9]{64}$/u;
const schema = "bim-ifc-scope-evidence/v1";
const roles = ["column", "slab", "section", "wall", "beam", "opening", "roof"] as const;
const scenarios = { column: "ifc-column-placement", slab: "ifc-slab-placement", section: "section-pagination", wall: "ifc-wall-body", beam: "ifc-beam-body", opening: "ifc-opening-body", roof: "ifc-roof-body" } as const;
type Role = typeof roles[number];
type Pointer = Readonly<{ path: string; pin: string }>;
type Proofs = Readonly<Record<Role, Pointer>>;
export type IfcScopeRuntimeV1 = Readonly<{ sourceCut: string; componentSha256: string; releaseSha256: string }>;
type Identity = Readonly<{ root: string; sourcePin: string; candidatePin: string; buildPin: string; signal: AbortSignal }>;
type Read = (path: string) => Promise<Uint8Array | undefined>;
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");

function object(bytes: Uint8Array): Record<string, unknown> {
  const value = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  assert.ok(value && typeof value === "object" && !Array.isArray(value), "Expected an IFC evidence record");
  return value;
}

function identity({ sourcePin, candidatePin, buildPin }: Identity) {
  return { sourcePin, candidatePin, buildPin };
}

/** 🪪 Keys the IFC scope checkpoint to one final source, packaged candidate and native build. */
export function ifcScopeEvidencePathV1(input: Identity): string {
  const { root } = input;
  assert.ok(isAbsolute(root) && resolve(root) === root && Object.values(identity(input)).every(value => digest.test(value)),
    "Expected an exact owned IFC release identity");
  const key = sha(Buffer.from(JSON.stringify(identity(input)))).slice(0, 24);
  return join(root, "ifc-geometry-proof-" + key + ".json");
}

async function verifyScopes(input: Identity, proofs: Proofs, read: Read, expectedRuntime?: IfcScopeRuntimeV1) {
  const { root, signal } = input;
  const readRequired = async (path: string) => {
    signal.throwIfAborted();
    const bytes = await read(path);
    signal.throwIfAborted();
    assert.ok(bytes, "Missing IFC scope evidence: " + basename(path));
    return bytes;
  };
  const [{ browserSuiteIdentityV1 }, column, slab, section, wall, beam, opening, roof] = await Promise.all([
    import("./bim-browser-suite.mjs"), import("./bim-ifc-column-placement-proof.ts"),
    import("./bim-ifc-slab-placement-proof.ts"), import("./bim-section-pagination-proof.ts"), import("./bim-ifc-wall-body-proof.ts"), import("./bim-ifc-beam-body-proof.ts"), import("./bim-ifc-opening-body-proof.ts"), import("./bim-ifc-roof-body-proof.ts"),
  ]);
  const standard = (await browserSuiteIdentityV1({ signal, profile: "standard" })).manifest.files;
  const paths = { column: column.ifcColumnPlacementScopeFilesV1, slab: slab.ifcSlabPlacementScopeFilesV1, section: section.sectionScopeFilesV1, wall: wall.ifcWallBodyScopeFilesV1, beam: beam.ifcBeamBodyScopeFilesV1, opening: opening.ifcOpeningBodyScopeFilesV1, roof: roof.ifcRoofBodyScopeFilesV1 };
  const reviewed = await Promise.all(roles.map(async role => {
    const authored = await Promise.all(paths[role].map(async path => {
      const bytes = await readRequired(join(import.meta.dirname, path));
      return { path, size: bytes.length, sha256: sha(bytes) };
    }));
    const expectedSuite = { version: 1, files: [...standard, ...authored] };
    const name = scenarios[role], pointer = proofs?.[role];
    assert.ok(pointer && typeof pointer.path === "string" && typeof pointer.pin === "string" && digest.test(pointer.pin),
      "Expected an exact IFC " + role + " proof pointer");
    const folder = dirname(pointer.path);
    assert.ok(resolve(pointer.path) === pointer.path && dirname(folder) === root && basename(folder).startsWith("acceptance-") &&
      basename(pointer.path) === name + "-scoped-proof.json", "IFC scope proof must belong to its own acceptance folder");

    const bytes = await readRequired(pointer.path);
    assert.equal(sha(bytes), pointer.pin, "IFC scope proof differs from its pin");
    const proof = object(bytes);
    assert.equal(proof.schema, "bim-" + name + "-scoped-proof/v1");
    for (const [field, expected] of Object.entries(identity(input))) assert.equal(proof[field], expected, "IFC scope " + field + " differs");
    const { sourceCut, componentSha256, releaseSha256, browserResultSha256, scopeInputsSha256 } = proof;
    assert.ok([sourceCut, componentSha256, releaseSha256, browserResultSha256, scopeInputsSha256]
      .every(value => typeof value === "string" && digest.test(value)), "Invalid IFC scoped result identity");

    const [browserBytes, suiteBytes, candidateBytes] = await Promise.all([
      readRequired(join(folder, name, name + "-result.json")),
      readRequired(join(folder, "pages-browser-suite.json")),
      readRequired(join(folder, "candidate.json")),
    ]);
    assert.equal(sha(browserBytes), browserResultSha256, "Mounted IFC result differs from its pin");
    assert.equal(sha(suiteBytes), scopeInputsSha256, "Mounted IFC suite differs from its pin");
    const suite = object(suiteBytes), candidate = object(candidateBytes);
    assert.equal(suite.version, 1, "Unsupported IFC scope manifest");
    assert.deepEqual(suite, expectedSuite, "The authored scoped suite differs from the mounted evidence");
    assert.deepEqual(suite.files, proof.inputs, "IFC scope input manifest differs");
    assert.ok(Array.isArray(suite.files) && suite.files.some(row => row?.path === "bim-" + name + "-browser.ts"),
      "Mounted IFC entry is missing from its captured suite");
    assert.equal(candidate.receiptSha256, input.candidatePin, "IFC browser candidate pin differs");
    assert.ok(typeof candidate.release === "string" && sha(Buffer.from(candidate.release)) === releaseSha256,
      "IFC browser release differs from its pin");

    const browser = object(browserBytes);
    assert.equal(browser.component, componentSha256, "Mounted IFC component differs from its pin");
    assert.deepEqual(browser.results, proof.results, "IFC scoped and mounted results differ");
    const { results } = browser;
    assert.ok(Array.isArray(results), "Missing mounted IFC outcomes");
    assert.deepEqual(results.map(row => row?.language), ["en", "de"], "Both IFC browser locales must pass");
    const exact = results.every(row => {
      if (role === "column") return row.columns === 4 && row.skipped === 2;
      if (role === "slab") return row.slabs === 2;
      if (role === "section") return row.targets === 70 && typeof row.view === "string" && row.view.length > 0;
      if (role === "beam") return Object.keys(row).length === 3 && row.beams === 1 && row.id === "ifc-0000000000000000000012";
      if (role === "opening") return Object.keys(row).length === 4 && row.openings === 1 && row.id === "ifc-0000000000000000000300" && typeof row.offset === "number" && Number.isFinite(row.offset) && Math.abs(row.offset - 0.45) < 1e-6;
      if (role === "roof") return Object.keys(row).length === 4 && row.roofs === 1 && row.id === "ifc-0000000000000000000302" && row.base === 3;
      return row.walls === 66 && typeof row.selected === "string" && row.selected.startsWith("ifc-");
    });
    assert.ok(exact, "Mounted IFC geometry or Section outcome is incomplete");
    const runtime = { sourceCut, componentSha256, releaseSha256 };
    if (expectedRuntime) assert.deepEqual(runtime, expectedRuntime, "IFC scope proof used a different guarded browser runtime");
    return runtime;
  }));
  for (const proof of reviewed.slice(1)) assert.deepEqual(proof, reviewed[0], "IFC scope proofs came from different source or runtime artifacts");
}

/** 📖 Rechecks the durable checkpoint and all mounted results before IFC release promotion. */
export async function readVerifiedIfcScopeEvidenceV1(input: Identity, read: Read, options: { allowMissing?: boolean; expectedRuntime?: IfcScopeRuntimeV1 } = {}): Promise<Pointer | undefined> {
  const path = ifcScopeEvidencePathV1(input);
  input.signal.throwIfAborted();
  const bytes = await read(path);
  input.signal.throwIfAborted();
  if (bytes === undefined && options.allowMissing) return undefined;
  assert.ok(bytes, "Missing IFC scope checkpoint");
  const checkpoint = object(bytes);
  assert.equal(checkpoint.schema, schema, "Unsupported IFC scope checkpoint");
  for (const [field, expected] of Object.entries(identity(input))) assert.equal(checkpoint[field], expected, "IFC checkpoint " + field + " differs");
  const { proofs } = checkpoint;
  assert.ok(proofs && typeof proofs === "object" && !Array.isArray(proofs), "Missing IFC scope proof pointers");
  await verifyScopes(input, proofs as Proofs, read, options.expectedRuntime);
  return { path, pin: sha(bytes) };
}

/** 📮 Publishes one fully verified checkpoint without replacing a concurrent result. */
export async function publishVerifiedIfcScopeEvidenceV1(input: Identity, proofs: Proofs, read: Read, expectedRuntime?: IfcScopeRuntimeV1): Promise<Pointer> {
  const path = ifcScopeEvidencePathV1(input);
  await verifyScopes(input, proofs, read, expectedRuntime);
  try {
    const pin = await publishBimCandidateReceiptV1(path, { schema, ...identity(input), proofs }, input.signal);
    return { path, pin };
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    const incumbent = await readVerifiedIfcScopeEvidenceV1(input, read, { expectedRuntime });
    assert.ok(incumbent, "Missing incumbent IFC scope checkpoint");
    return incumbent;
  }
}
