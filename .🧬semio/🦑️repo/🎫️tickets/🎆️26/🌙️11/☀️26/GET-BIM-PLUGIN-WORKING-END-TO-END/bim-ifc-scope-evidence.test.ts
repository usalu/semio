import { expect, test } from "bun:test";
import { mkdir, mkdtemp, readFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { ifcScopeEvidencePathV1, publishVerifiedIfcScopeEvidenceV1, readVerifiedIfcScopeEvidenceV1 } from "./bim-ifc-scope-evidence.ts";

const digest = (value: string) => value.repeat(64);
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const json = (value: unknown) => Buffer.from(JSON.stringify(value, null, 2) + "\n");

async function sample() {
  const parent = join(import.meta.dirname, "🗑️generated");
  await mkdir(parent, { recursive: true });
  const root = await mkdtemp(join(parent, "is-"));
  const key = { root, sourcePin: digest("1"), candidatePin: digest("2"), buildPin: digest("3"), signal: new AbortController().signal };
  const shared = { sourceCut: digest("4"), componentSha256: digest("5"), releaseSha256: sha(Buffer.from("release descriptor")) };
  const files = new Map<string, Uint8Array>();
  const [{ browserSuiteIdentityV1 }, column, slab, section, wall, beam, opening, roof] = await Promise.all([
    import("./bim-browser-suite.mjs"), import("./bim-ifc-column-placement-proof.ts"),
    import("./bim-ifc-slab-placement-proof.ts"), import("./bim-section-pagination-proof.ts"), import("./bim-ifc-wall-body-proof.ts"), import("./bim-ifc-beam-body-proof.ts"), import("./bim-ifc-opening-body-proof.ts"), import("./bim-ifc-roof-body-proof.ts"),
  ]);
  const standard = (await browserSuiteIdentityV1({ signal: key.signal, profile: "standard" })).manifest.files;
  const scopePaths = { column: column.ifcColumnPlacementScopeFilesV1, slab: slab.ifcSlabPlacementScopeFilesV1, section: section.sectionScopeFilesV1, wall: wall.ifcWallBodyScopeFilesV1, beam: beam.ifcBeamBodyScopeFilesV1, opening: opening.ifcOpeningBodyScopeFilesV1, roof: roof.ifcRoofBodyScopeFilesV1 };
  const pointer = async (kind: "column" | "slab" | "section" | "wall" | "beam" | "opening" | "roof") => {
    const name = kind === "section" ? "section-pagination" : kind === "wall" ? "ifc-wall-body" : kind === "beam" ? "ifc-beam-body" : kind === "opening" ? "ifc-opening-body" : kind === "roof" ? "ifc-roof-body" : "ifc-" + kind + "-placement";
    const folder = join(root, "acceptance-" + kind);
    const result = kind === "column" ? { columns: 4, skipped: 2 } : kind === "slab" ? { slabs: 2 } : kind === "wall" ? { walls: 66, selected: "ifc-wall-1" } : kind === "beam" ? { beams: 1, id: "ifc-0000000000000000000012" } : kind === "opening" ? { openings: 1, id: "ifc-0000000000000000000300", offset: 0.45 } : kind === "roof" ? { roofs: 1, id: "ifc-0000000000000000000302", base: 3 } : { view: "Section-1", targets: 70 };
    const results = ["en", "de"].map(language => ({ language, ...result }));
    const inputs = [...standard, ...await Promise.all(scopePaths[kind].map(async path => {
      const bytes = await readFile(join(import.meta.dirname, path));
      return { path, size: bytes.length, sha256: sha(bytes) };
    }))];
    const browser = json({ component: shared.componentSha256, results });
    const data = json({
      schema: "bim-" + name + "-scoped-proof/v1", sourcePin: key.sourcePin, candidatePin: key.candidatePin, buildPin: key.buildPin,
      ...shared, inputs, results, scopeInputsSha256: sha(json({ version: 1, files: inputs })), browserResultSha256: sha(browser),
    });
    const path = join(folder, name + "-scoped-proof.json");
    files.set(join(folder, name, name + "-result.json"), browser);
    files.set(join(folder, "pages-browser-suite.json"), json({ version: 1, files: inputs }));
    files.set(join(folder, "candidate.json"), json({ receiptSha256: key.candidatePin, release: "release descriptor" }));
    files.set(path, data);
    return { path, pin: sha(data) };
  };
  const pointers = { column: await pointer("column"), slab: await pointer("slab"), section: await pointer("section"), wall: await pointer("wall"), beam: await pointer("beam"), opening: await pointer("opening"), roof: await pointer("roof") };
  const read = async (path: string): Promise<Uint8Array | undefined> => {
    if (files.has(path)) return files.get(path);
    try { return await readFile(path); }
    catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined; throw error; }
  };
  return { key, shared, files, pointers, read, close: () => rm(root, { recursive: true, force: true }) };
}

test("IFC promotion checkpoint requires all exact bilingual mounted receipts", async () => {
  const { key, pointers, read, close } = await sample();
  try {
    await expect(readVerifiedIfcScopeEvidenceV1(key, read)).rejects.toThrow("Missing IFC scope checkpoint");
    await expect(readVerifiedIfcScopeEvidenceV1(key, read, { allowMissing: true })).resolves.toBeUndefined();
    const missing = { ...pointers, section: undefined } as unknown as typeof pointers;
    await expect(publishVerifiedIfcScopeEvidenceV1(key, missing, read)).rejects.toThrow("Expected an exact IFC section proof pointer");
    const missingWall = { ...pointers, wall: undefined } as unknown as typeof pointers;
    await expect(publishVerifiedIfcScopeEvidenceV1(key, missingWall, read)).rejects.toThrow("Expected an exact IFC wall proof pointer");
    const missingBeam = { ...pointers, beam: undefined } as unknown as typeof pointers;
    await expect(publishVerifiedIfcScopeEvidenceV1(key, missingBeam, read)).rejects.toThrow("Expected an exact IFC beam proof pointer");
    const missingRoof = { ...pointers, roof: undefined } as unknown as typeof pointers;
    await expect(publishVerifiedIfcScopeEvidenceV1(key, missingRoof, read)).rejects.toThrow("Expected an exact IFC roof proof pointer");
    const recorded = await publishVerifiedIfcScopeEvidenceV1(key, pointers, read);
    expect(recorded.path).toBe(ifcScopeEvidencePathV1(key));
    expect(await readVerifiedIfcScopeEvidenceV1(key, read)).toEqual(recorded);
    expect(await publishVerifiedIfcScopeEvidenceV1(key, pointers, read)).toEqual(recorded);
  } finally { await close(); }
});

test("wrong proof identity, capture digest or mounted bytes cannot authorize promotion", async () => {
  const { key, files, pointers, read, close } = await sample();
  try {
    const correct = files.get(pointers.slab.path)!;
    for (const [field, value] of [["candidatePin", digest("9")], ["scopeInputsSha256", digest("9")], ["results", [{ language: "en", slabs: 2 }]]] as const) {
      const bad = json({ ...JSON.parse(Buffer.from(correct).toString()), [field]: value });
      files.set(pointers.slab.path, bad);
      await expect(publishVerifiedIfcScopeEvidenceV1(key, { ...pointers, slab: { ...pointers.slab, pin: sha(bad) } }, read)).rejects.toThrow();
    }
    files.set(pointers.slab.path, correct);
    await publishVerifiedIfcScopeEvidenceV1(key, pointers, read);
    files.set(join(key.root, "acceptance-slab", "ifc-slab-placement", "ifc-slab-placement-result.json"), json({ replaced: true }));
    await expect(readVerifiedIfcScopeEvidenceV1(key, read, { allowMissing: true })).rejects.toThrow("Mounted IFC result differs from its pin");
  } finally { await close(); }
});

test("a byte-consistent Section check with 69 targets cannot certify pagination", async () => {
  const { key, files, pointers, read, close } = await sample();
  try {
    const path = pointers.section.path;
    const proof = JSON.parse(Buffer.from(files.get(path)!).toString("utf8"));
    const results = proof.results.map((row: {language: string; view: string; targets: number}) => ({ ...row, targets: 69 }));
    const result = json({ component: proof.componentSha256, results });
    files.set(join(key.root, "acceptance-section", "section-pagination", "section-pagination-result.json"), result);
    const bytes = json({ ...proof, results, browserResultSha256: sha(result) });
    files.set(path, bytes);
    await expect(publishVerifiedIfcScopeEvidenceV1(key, { ...pointers, section: { path, pin: sha(bytes) } }, read))
      .rejects.toThrow("Mounted IFC geometry or Section outcome is incomplete");
  } finally { await close(); }
});

test("self-consistent substituted Section suite cannot authorize promotion", async () => {
  const { key, files, pointers, read, close } = await sample();
  try {
    const path = pointers.section.path, folder = join(key.root, "acceptance-section");
    const proof = JSON.parse(Buffer.from(files.get(path)!).toString("utf8"));
    const inputs = proof.inputs.map((row: {path:string;size:number;sha256:string}) =>
      row.path === "bim-section-pagination-browser.ts" ? { ...row, sha256: digest("9") } : row);
    const suite = json({ version: 1, files: inputs });
    files.set(join(folder, "pages-browser-suite.json"), suite);
    const bytes = json({ ...proof, inputs, scopeInputsSha256: sha(suite) });
    files.set(path, bytes);
    await expect(publishVerifiedIfcScopeEvidenceV1(key, { ...pointers, section: { path, pin: sha(bytes) } }, read))
      .rejects.toThrow("authored scoped suite differs");
  } finally { await close(); }
});

test("wall result requires exactly 66 walls and an IFC selected target in both languages", async () => {
  const { key, files, pointers, read, close } = await sample();
  try {
    const path = pointers.wall.path;
    const proof = JSON.parse(Buffer.from(files.get(path)!).toString("utf8"));
    for (const change of [{ walls: 65 }, { selected: "other" }, { language: "fr" }]) {
      const results = proof.results.map((row: object, index: number) => index === 1 ? { ...row, ...change } : row);
      const browser = json({ component: proof.componentSha256, results });
      files.set(join(key.root, "acceptance-wall", "ifc-wall-body", "ifc-wall-body-result.json"), browser);
      const bytes = json({ ...proof, results, browserResultSha256: sha(browser) });
      files.set(path, bytes);
      await expect(publishVerifiedIfcScopeEvidenceV1(key, { ...pointers, wall: { path, pin: sha(bytes) } }, read)).rejects.toThrow();
    }
  } finally { await close(); }
});

test("a different sealed runtime cannot publish or reuse an IFC scope checkpoint", async () => {
  const { key, shared, pointers, read, close } = await sample();
  const wrongRuntime = { ...shared, componentSha256: digest("f") };
  try {
    await expect(publishVerifiedIfcScopeEvidenceV1(key, pointers, read, wrongRuntime)).rejects.toThrow("different guarded browser runtime");
    await expect(readVerifiedIfcScopeEvidenceV1(key, read, { allowMissing: true })).resolves.toBeUndefined();
    const recorded = await publishVerifiedIfcScopeEvidenceV1(key, pointers, read, shared);
    await expect(readVerifiedIfcScopeEvidenceV1(key, read, { expectedRuntime: shared })).resolves.toEqual(recorded);
    await expect(readVerifiedIfcScopeEvidenceV1(key, read, { expectedRuntime: wrongRuntime })).rejects.toThrow("different guarded browser runtime");
  } finally { await close(); }
});

test("beam proof requires one exact identified beam in each language", async () => {
  const { key, files, pointers, read, close } = await sample();
  try {
    const path = pointers.beam.path, proof = JSON.parse(Buffer.from(files.get(path)!).toString("utf8"));
    for (const change of [{ beams: 0 }, { beams: 2 }, { id: "ifc-0000000000000000000013" }, { language: "fr" }, { extra: true }]) {
      const results = proof.results.map((row: object, index: number) => index === 1 ? { ...row, ...change } : row);
      const browser = json({ component: proof.componentSha256, results });
      files.set(join(key.root, "acceptance-beam", "ifc-beam-body", "ifc-beam-body-result.json"), browser);
      const bytes = json({ ...proof, results, browserResultSha256: sha(browser) });
      files.set(path, bytes);
      await expect(publishVerifiedIfcScopeEvidenceV1(key, { ...pointers, beam: { path, pin: sha(bytes) } }, read)).rejects.toThrow();
    }
  } finally { await close(); }
});

test("opening evidence is required before publishing an IFC checkpoint", async () => {
  const { key, pointers, read, close } = await sample();
  try {
    const missing = { ...pointers, opening: undefined } as unknown as typeof pointers;
    await expect(publishVerifiedIfcScopeEvidenceV1(key, missing, read)).rejects.toThrow("Expected an exact IFC opening proof pointer");
  } finally { await close(); }
});

test("opening proof rejects wrong artifact, geometry and locale", async () => {
  const { key, shared, files, pointers, read, close } = await sample();
  try {
    const path = pointers.opening.path, proof = JSON.parse(Buffer.from(files.get(path)!).toString("utf8"));
    for (const change of [{ openings: 0 }, { id: "ifc-wrong" }, { offset: 0.451 }, { language: "fr" }, { extra: true }]) {
      const results = proof.results.map((row: object, index: number) => index === 1 ? { ...row, ...change } : row);
      const browser = json({ component: proof.componentSha256, results });
      files.set(join(key.root, "acceptance-opening", "ifc-opening-body", "ifc-opening-body-result.json"), browser);
      const bytes = json({ ...proof, results, browserResultSha256: sha(browser) });
      files.set(path, bytes);
      await expect(publishVerifiedIfcScopeEvidenceV1(key, { ...pointers, opening: { path, pin: sha(bytes) } }, read, shared)).rejects.toThrow();
    }
    const browser = json({ component: digest("f"), results: proof.results });
    files.set(join(key.root, "acceptance-opening", "ifc-opening-body", "ifc-opening-body-result.json"), browser);
    const bytes = json({ ...proof, componentSha256: digest("f"), browserResultSha256: sha(browser) });
    files.set(path, bytes);
    await expect(publishVerifiedIfcScopeEvidenceV1(key, { ...pointers, opening: { path, pin: sha(bytes) } }, read, shared)).rejects.toThrow("different guarded browser runtime");
  } finally { await close(); }
});

test("roof proof requires exact bilingual count, identity and base height", async () => {
  const { key, files, pointers, read, close } = await sample();
  try {
    const path = pointers.roof.path, proof = JSON.parse(Buffer.from(files.get(path)!).toString("utf8"));
    for (const change of [{ roofs: 0 }, { roofs: 2 }, { id: "ifc-0000000000000000000303" }, { base: 3.1 }, { base: 3.0000001 }, { language: "fr" }, { extra: true }]) {
      const results = proof.results.map((row: object, index: number) => index === 1 ? { ...row, ...change } : row);
      const browser = json({ component: proof.componentSha256, results });
      files.set(join(key.root, "acceptance-roof", "ifc-roof-body", "ifc-roof-body-result.json"), browser);
      const bytes = json({ ...proof, results, browserResultSha256: sha(browser) });
      files.set(path, bytes);
      await expect(publishVerifiedIfcScopeEvidenceV1(key, { ...pointers, roof: { path, pin: sha(bytes) } }, read)).rejects.toThrow();
    }
  } finally { await close(); }
});
