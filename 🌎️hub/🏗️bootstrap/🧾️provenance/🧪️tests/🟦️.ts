import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { retentionReferenceSchema as cargoReferenceSchema } from "@semio-tech/process/artifacts/native-build/receipt/retention/reference/schema";
import { readCompletedCargoPublicationReferenceV1 } from "@semio-tech/process/artifacts/native-build/receipt/retention/reference";
import { observePhysicalFileV1, type FileObservationControlV1 } from "@semio-tech/framework-filesystem/observation";
import { readTrustedCatalogPublicationProvenanceV1, trustedCatalogByteClaimV1, trustedCatalogProvenancePathV1, writeTrustedCatalogPublicationProvenanceV1 } from "../🟦️.ts";

type FixtureFileNameV1 = "component" | "descriptor" | "actor" | "cargo" | "policy" | "compiler";

interface ProvenanceFixtureV1 {
  readonly profileId: string;
  readonly generationId: string;
  readonly revision: string;
  readonly files: Readonly<Record<FixtureFileNameV1, string>>;
  readonly refusals: readonly string[];
}

interface DigestOracleV1 {
  readonly files: Readonly<Record<FixtureFileNameV1, string>>;
  readonly bundle: string;
  readonly pointer: string;
  readonly provenanceFile: string;
}

/** 📖 Reads one JSON file next to this test as the given fixture type. */
function readJsonV1<T>(relative: string): T {
  return JSON.parse(readFileSync(join(import.meta.dir, relative), "utf8")) as T;
}

/** ⏱️ Builds the observation control of one test run with a fixed byte, work and time budget. */
function controlV1(): FileObservationControlV1 {
  const started = Date.now();
  return { maxBytes: 128 * 1024 * 1024, maxWork: 65536, chunkBytes: 1024 * 1024, cancelled: () => false, remainingMs: () => 60_000 - (Date.now() - started), onProgress: () => {} };
}

/** 🧾 Writes, reads and breaks the provenance of one neutral trusted catalog under `repoRoot`; the Cargo suite of the Hub reuses it through the factory, so it stays an export. */
async function testTrustedCatalogProvenanceV1(repoRoot: string): Promise<void> {
  const fixture = readJsonV1<ProvenanceFixtureV1>("🧫️fixtures/🔣️.json");
  const oracle = readJsonV1<DigestOracleV1>("🧫️digests/🔣️.json");
  const control = controlV1();
  const evidence = process.env.SEMIO_TEST_ARTIFACT_DIR;
  expect(evidence).toBeTruthy();
  const root = mkdtempSync(join(evidence!, "p-"));
  const catalog = join(root, "trusted-catalog");
  const generation = join(catalog, "generations", fixture.generationId);
  mkdirSync(generation, { recursive: true });
  const names: readonly FixtureFileNameV1[] = ["component", "descriptor", "actor", "cargo"];
  for (const name of [...names, "compiler" as const]) writeFileSync(join(generation, name), fixture.files[name]);
  const claim = (name: string) => trustedCatalogByteClaimV1(generation, join(generation, name), control);
  const bundle = { profiles: [{ id: fixture.profileId, generationId: fixture.generationId }], packages: [] };
  writeFileSync(join(generation, "trusted-catalog.json"), JSON.stringify(bundle));
  const observation = join(catalog, "provenance", "generations", fixture.generationId, "n");
  mkdirSync(observation, { recursive: true });
  for (const name of ["cargo", "actor"] as const) writeFileSync(join(observation, name), fixture.files[name]);
  for (const name of [...names, "compiler" as const]) expect((await claim(name)).sha256, name).toBe(oracle.files[name]);
  const bundleClaim = await claim("trusted-catalog.json");
  expect(bundleClaim.sha256).toBe(oracle.bundle);
  const componentClaim = await claim("component");
  const compilerClaim = await claim("compiler");
  const producer = {
    schema: "semio.hub.trusted-catalog-producer/v1" as const,
    profileId: fixture.profileId,
    generationId: fixture.generationId,
    bundle: bundleClaim,
    packages: [{
      pluginId: "neutral",
      packageId: "semio:neutral",
      cargoPackage: "neutral",
      component: componentClaim,
      descriptor: await claim("descriptor"),
      cargoInvocations: [
        readCompletedCargoPublicationReferenceV1({ version: 1, mode: "release", kind: "component", pass: "component-release", receiptSha256: "1".repeat(64), indexSha256: "2".repeat(64), originalArtifact: { path: join(generation, "component"), sha256: componentClaim.sha256, byteLength: fixture.files.component.length } }),
        readCompletedCargoPublicationReferenceV1({ version: 1, mode: "release", kind: "emitter", pass: "descriptor-emitter", receiptSha256: "3".repeat(64), indexSha256: "4".repeat(64), originalArtifact: { path: join(generation, "compiler"), sha256: compilerClaim.sha256, byteLength: fixture.files.compiler.length } }),
      ],
      browserActor: await observePhysicalFileV1(join(observation, "actor"), control),
    }],
  };
  const producerPath = join(observation, "p.json");
  writeFileSync(producerPath, JSON.stringify(producer));
  const pointer = { profileId: fixture.profileId, generationId: fixture.generationId, bundleSha256: producer.bundle.sha256, publicationRevision: fixture.revision };
  const pointerPath = join(catalog, "current.json");
  writeFileSync(pointerPath, JSON.stringify(pointer));
  const pointerSha256 = createHash("sha256").update(readFileSync(pointerPath)).digest("hex");
  expect(pointerSha256).toBe(oracle.pointer);
  await expect(readTrustedCatalogPublicationProvenanceV1(root, control)).rejects.toThrow();
  const published = await writeTrustedCatalogPublicationProvenanceV1(root, producerPath, control);
  expect(published).toBe(trustedCatalogProvenancePathV1(root, pointerSha256));
  expect(published).toBe(join(catalog, "provenance", oracle.provenanceFile));
  const read = await readTrustedCatalogPublicationProvenanceV1(root, control);
  expect(read.generation).toEqual(producer);
  const ajv = new Ajv({ strict: false });
  const schema = readJsonV1<{ $id: string }>("../🧬️schema/🔣️.json");
  ajv.addSchema(cargoReferenceSchema);
  ajv.addSchema(schema);
  for (const [name, value] of [["GenerationProducerV1", producer], ["PublicationProducerV1", read.record]] as const) {
    const validate = ajv.getSchema(schema.$id + "#/$defs/" + name);
    expect(validate).toBeTruthy();
    expect(validate!(value)).toBe(true);
  }
  const hash = Buffer.from(await crypto.subtle.digest("SHA-256", readFileSync(producerPath))).toString("hex");
  expect(hash).toBe(read.record.producer.sha256);
  const drifts: readonly (readonly [string, string])[] = [
    [pointerPath, JSON.stringify({ ...pointer, publicationRevision: "2" })],
    [join(generation, "trusted-catalog.json"), "{}"],
    [producerPath, "{}"],
    [join(generation, "component"), "changed"],
  ];
  for (const [path, text] of drifts) {
    const before = readFileSync(path);
    writeFileSync(path, text);
    await expect(readTrustedCatalogPublicationProvenanceV1(root, control)).rejects.toThrow();
    writeFileSync(path, before);
  }
  await expect(writeTrustedCatalogPublicationProvenanceV1(root, join(repoRoot, "package.json"), control)).rejects.toThrow();
  const escaped = join(root, "escaped-observation");
  renameSync(observation, escaped);
  symlinkSync(escaped, observation, process.platform === "win32" ? "junction" : "dir");
  await expect(readTrustedCatalogPublicationProvenanceV1(root, control)).rejects.toThrow();
  await expect(writeTrustedCatalogPublicationProvenanceV1(root, producerPath, control)).rejects.toThrow();
  rmSync(observation);
  renameSync(escaped, observation);
  const durable = readFileSync(published);
  rmSync(join(root, "diagnostics"), { recursive: true, force: true });
  expect(readFileSync(published)).toEqual(durable);
  await readTrustedCatalogPublicationProvenanceV1(root, control);
  expect(() => readCompletedCargoPublicationReferenceV1({ ...producer.packages[0]!.cargoInvocations[0], origin: { workspace: "/foreign" } })).toThrow();
  expect(existsSync(published)).toBe(true);
  rmSync(root, { recursive: true, force: true });
}

/** 🧾 The provenance test as the Cargo suite of the Hub consumes it. */
export function createTrustedCatalogProvenanceTests(): Readonly<{ testTrustedCatalogProvenanceV1: typeof testTrustedCatalogProvenanceV1 }> {
  return { testTrustedCatalogProvenanceV1 };
}

if (import.meta.main) test("trusted catalog provenance is written, read, schema valid and refuses every drift, matching the Python digest oracle", () => testTrustedCatalogProvenanceV1(process.cwd()), 120_000);
