import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { isAbsolute, join, resolve } from "node:path";
import Ajv from "ajv";
import { afterEach, describe, expect, it } from "vitest";
import {
  buildTrustedStdioCatalogV1,
  encodeTrustedStdioCatalogV1,
  loadFirstPartyStdioNativeCodecReceipts,
  publishTrustedStdioCatalogV1,
  verifyStdioNativeCodecReceipts,
} from "../../✅️trusted-stdio-catalog/🟦️.ts";

const fixtureRoot = join(import.meta.dirname, "../🧫️fixtures/🧬️trusted-stdio-catalog");
const schemaRoot = join(import.meta.dirname, "../../🧬️schema/🧬️trusted-stdio-catalog");
const fixture = JSON.parse(readFileSync(join(fixtureRoot, "🔣️.json"), "utf8")) as {
  readonly schemaVersion: 1;
  readonly nativeOwners: Readonly<Record<string, number>>;
  readonly videoOwner: { readonly owner: "stdio-video"; readonly artifact: string; readonly kind: string; readonly schema: string; readonly factoryId: string; readonly extension: string; readonly protocol: string; readonly packSchemaHash: string };
  readonly multipleStandards: { readonly artifactKind: string; readonly artifactSchemas: readonly string[]; readonly factoryIds: readonly string[] };
  readonly selections: readonly { readonly id: string; readonly excludedKinds: readonly string[]; readonly expectedCodecCount?: number; readonly expectedOpenTargetCount: number }[];
  readonly expectedPublication: string;
  readonly expectedHubBundle: string;
  readonly structuralCodec: { readonly artifactKind: string; readonly packSchemaHash: string; readonly protocolSourceSha256: string };
  readonly hostile: { readonly digestMismatch: string; readonly identityMismatch: string; readonly missingProtocol: string; readonly missingDefinition: string };
};
const schema = JSON.parse(readFileSync(join(schemaRoot, "🔣️.json"), "utf8"));
const temporaryRoots: string[] = [];
const testRoot = (): string => {
  const output = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!output || !isAbsolute(output)) throw new Error("SEMIO_TEST_ARTIFACT_DIR must name an absolute caller-owned test output root");
  mkdirSync(output, { recursive: true });
  const directory = mkdtempSync(join(output, "trusted-stdio-catalog-"));
  temporaryRoots.push(directory);
  return directory;
};

afterEach(() => {
  while (temporaryRoots.length) rmSync(temporaryRoots.pop()!, { recursive: true, force: true });

});

describe("trusted stdio catalog", () => {
  it("matches the language-neutral fixture schema and publishes all contributed first-party codecs", () => {
    const ajv = new Ajv({ strict: true, allErrors: true });
    ajv.addSchema(schema);

    const receiptSchema = JSON.parse(readFileSync(join(import.meta.dirname, "../../../📇️catalog/🧬️schema/🔣️.json"), "utf8"));
    ajv.addSchema(receiptSchema);
    const validateReceipts = ajv.getSchema(`${receiptSchema.$id}#/$defs/NativeCodecFactories`)!;
    const source = JSON.parse(readFileSync(join(import.meta.dirname, "../../../🔌️plugin/📇️catalog/📜️native-codec-factories.json"), "utf8"));
    expect(validateReceipts(source), JSON.stringify(validateReceipts.errors)).toBe(true);
    const extra = structuredClone(source);
    extra.receipts[0].pack_schema_sha256 = extra.receipts[0].pack_schema_hash;
    expect(validateReceipts(extra)).toBe(false);
    const catalog = buildTrustedStdioCatalogV1();
    const validateCatalog = ajv.getSchema(`${schema.$id}#/$defs/TrustedStdioCatalogV1`);
    expect(validateCatalog).toBeTruthy();
    expect(validateCatalog!(catalog), JSON.stringify(validateCatalog!.errors)).toBe(true);
    expect(catalog.nativeCodecs).toHaveLength(loadFirstPartyStdioNativeCodecReceipts().length);
    const expectedFactories=source.receipts.map((row:{artifact_kind:string;artifact_schema:string;factory_id:string})=>[row.artifact_kind,row.artifact_schema,row.factory_id].join("\0")).sort();
    expect(catalog.nativeCodecs.map(row=>[row.artifactKind,row.artifactSchema,row.factoryId].join("\0")).sort()).toEqual(expectedFactories);
    const sourcePayload = JSON.parse(readFileSync(join(import.meta.dirname, "../../📜️native-catalog.json"), "utf8"));
    expect(catalog.openTargets).toEqual(sourcePayload.openTargets);
    expect(catalog.publication).toBe(fixture.expectedPublication);
    expect(catalog.hubBundle).toBe(fixture.expectedHubBundle);
    expect(catalog.pluginId).toBe("stdio");
    expect(catalog.packageId).toBe("semio:stdio");
    const textCatalog = buildTrustedStdioCatalogV1(undefined, undefined, "stdio-text");
    const json = textCatalog.nativeCodecs.find((row) => row.artifactKind === "s.stdio.json");
    expect(json?.factoryId).toBe("stdio.native.json.v1");
    expect(textCatalog.openTargets[0]?.packSchemaHash).toBe(json?.packSchemaHash);
  });

  it("publishes every independently owned native catalog", () => {
    const ajv = new Ajv({ strict: true, allErrors: true });
    ajv.addSchema(schema);
    const validate = ajv.getSchema(`${schema.$id}#/$defs/TrustedNativeCatalogV1`)!;
    for (const [owner, count] of Object.entries(fixture.nativeOwners)) {
      const catalog = buildTrustedStdioCatalogV1(undefined, undefined, owner);
      expect(validate(catalog), JSON.stringify(validate.errors)).toBe(true);
      expect(catalog.pluginId).toBe(owner);
      expect(catalog.packageId).toBe(`semio:${owner}`);
      expect(catalog.nativeCodecs).toHaveLength(count);
      expect(catalog.openTargets).toHaveLength(owner === "stdio-text" ? 1 : 0);
    }
  });

  it("separates declared pack identities from Node crypto SHA-256 of every contributed protocol source", () => {
    const receipts = Object.keys(fixture.nativeOwners).flatMap(owner => loadFirstPartyStdioNativeCodecReceipts(undefined, owner));
    const codecs = verifyStdioNativeCodecReceipts(receipts);
    expect(codecs).toHaveLength(receipts.length);
    const kinds = codecs.map((row) => [row.artifactKind, row.artifactSchema, row.factoryId].join("\0"));
    expect(new Set(kinds).size).toBe(receipts.length);
    expect(kinds).toEqual([...kinds].sort((left, right) => (left < right ? -1 : left > right ? 1 : 0)));
    const multiple = codecs.filter(row => row.artifactKind === fixture.multipleStandards.artifactKind);
    expect(multiple.map(row => row.artifactSchema).sort()).toEqual([...fixture.multipleStandards.artifactSchemas].sort());
    expect(multiple.map(row => row.factoryId).sort()).toEqual([...fixture.multipleStandards.factoryIds].sort());
    expect(() => verifyStdioNativeCodecReceipts([receipts[0]!, receipts[0]!])).toThrow(/duplicate native codec/);
    expect(() => verifyStdioNativeCodecReceipts([receipts[0]!, { ...receipts[0]!, factoryId: "stdio.native.foreign.v1" }])).toThrow(/duplicate native codec schema/);
    for (const receipt of receipts) {
      expect(createHash("sha256").update(readFileSync(receipt.protocolPath)).digest("hex")).toBe(receipt.protocolSourceSha256);
    }
    const las = codecs.find((row) => row.artifactKind === fixture.structuralCodec.artifactKind)!;
    expect(las.packSchemaHash).toBe(fixture.structuralCodec.packSchemaHash);
    expect(las.protocolSourceSha256).toBe(fixture.structuralCodec.protocolSourceSha256);
    expect(las.packSchemaHash).not.toBe(las.protocolSourceSha256);
    for (const row of codecs) {
      expect(row.packSchemaHash).toMatch(/^[0-9a-f]{64}$/);
      expect(row.packSchemaHash).not.toBe("0".repeat(64));
    }
  });

  it("writes a committed catalog whose bytes hash under the Node crypto oracle", () => {
    const outDir = testRoot();
    const receipt = publishTrustedStdioCatalogV1({ outDir });
    expect(receipt.publication).toBe("committed");
    expect(receipt.catalog.nativeCodecs).toHaveLength(loadFirstPartyStdioNativeCodecReceipts().length);
    const written = readFileSync(join(outDir, "trusted-stdio-catalog.json"));
    expect(createHash("sha256").update(written).digest("hex")).toBe(receipt.catalogSha256);
    expect(written.toString("utf8")).toBe(encodeTrustedStdioCatalogV1(receipt.catalog));
    expect(JSON.parse(written.toString("utf8")).hubBundle).toBe("withheld");
  });

  it("fails closed on digest-mismatched and missing protocol receipts", () => {
    const receipts = loadFirstPartyStdioNativeCodecReceipts();
    const first = receipts[0]!;
    expect(() => verifyStdioNativeCodecReceipts([{ ...first, protocolSourceSha256: "ab".repeat(32) }])).toThrow(new RegExp(fixture.hostile.digestMismatch));
    const outDir = testRoot();
    expect(() => verifyStdioNativeCodecReceipts([{ ...first, packSchemaHash: "ab".repeat(32) }])).toThrow(new RegExp(fixture.hostile.identityMismatch));
    expect(() => verifyStdioNativeCodecReceipts([{ ...first, artifactDefinitionPath: join(outDir, "absent.definition.json") }])).toThrow(new RegExp(fixture.hostile.missingDefinition));
    expect(() => verifyStdioNativeCodecReceipts([{ ...first, protocolPath: join(outDir, "absent.protocol.semio") }])).toThrow(new RegExp(fixture.hostile.missingProtocol));

  });
  it("publishes exact selected owner inventories including empty and JSON-absent selections", () => {
    const receipts = loadFirstPartyStdioNativeCodecReceipts(undefined, "stdio-text");
    const current = buildTrustedStdioCatalogV1(undefined, undefined, "stdio-text");
    for (const vector of fixture.selections) {
      const selected = receipts.filter(row => !vector.excludedKinds.includes("*") && !vector.excludedKinds.includes(row.artifactKind));
      const openTargets = current.openTargets.filter(row => selected.some(codec => codec.factoryId === row.factoryId));
      const receipt = publishTrustedStdioCatalogV1({ outDir: testRoot(), owner: "stdio-text", inventory: { receipts: selected, openTargets } });
      expect(receipt.catalog.nativeCodecs).toHaveLength(vector.expectedCodecCount ?? selected.length);
      expect(receipt.catalog.openTargets).toHaveLength(vector.expectedOpenTargetCount);
      expect(createHash("sha256").update(readFileSync(receipt.outPath)).digest("hex")).toBe(receipt.catalogSha256);
    }
    expect(() => buildTrustedStdioCatalogV1(undefined, { receipts: [], openTargets: current.openTargets }, "stdio-text")).toThrow(/open target.*codec/);
    expect(() => buildTrustedStdioCatalogV1(undefined, { receipts, openTargets: [...current.openTargets, ...current.openTargets] }, "stdio-text")).toThrow(/duplicate open target/);
  });

  it("rejects cross-owner receipt substitution even for valid artifact sources", () => {
    const repoRoot = testRoot();
    const { owner, kind, artifact, factoryId, extension, protocol, packSchemaHash } = fixture.videoOwner;
    const directory = join(repoRoot, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts", artifact);
    const composition = join(directory, "🧩️composition");
    const protocolPath = join(directory, "📡️.protocol.semio");
    const artifactDefinitionPath = join(directory, "📜️artifact-definition.json");
    mkdirSync(composition, { recursive: true });
    writeFileSync(protocolPath, protocol);
    writeFileSync(artifactDefinitionPath, JSON.stringify({ id: kind, codecs: [{ native_factory: { factory_id: factoryId, artifact_kind: kind, artifact_schema: fixture.videoOwner.schema, extension, pack_schema_hash: packSchemaHash } }] }));
    writeFileSync(join(composition, "🔣️.json"), JSON.stringify({ schema: "semio.stdio.composition-contribution/v1", nativeFactories: [{ owner, factoryId }] }));
    const protocolSourceSha256 = createHash("sha256").update(protocol).digest("hex");
    const projectionDirectory = join(repoRoot, "🌎️hub/🧩️compositions/🗄️stdio/🔌️plugin/📇️catalog");
    const ownerDirectory = join(repoRoot, "🌎️hub/🧩️compositions/🗄️stdio/🧩️composition");
    const projectionPath = join(projectionDirectory, "📜️native-codec-factories-video.json");
    mkdirSync(projectionDirectory, { recursive: true });
    mkdirSync(ownerDirectory, { recursive: true });
    writeFileSync(join(ownerDirectory, "🔣️.json"), JSON.stringify({ schema: "semio.stdio.composition-owners/v1", owners: [{ id: "stdio-video", root: "🧩️extensions/🎬️video/🦀️.rs", main: false }] }));
    const projection = {
      schema: "semio.stdio.native-openable-catalog-provider/v1", provider_id: "stdio-video/native-codecs/v1", plugin_id: "stdio-video", package_id: "semio:stdio-video",
      receipts: [{ artifact, factory_id: factoryId, descriptor_codec_id: "stdio.video-fixture.codec", runtime_capability_id: "stdio.video-fixture.runtime", artifact_kind: kind, artifact_schema: fixture.videoOwner.schema, extension, pack_schema_hash: packSchemaHash, protocol_source_sha256: protocolSourceSha256, protocol_path: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/${artifact}/📡️.protocol.semio`, definition_path: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/${artifact}/📜️artifact-definition.json` }],
    };
    writeFileSync(projectionPath, JSON.stringify(projection));
    const receipts = loadFirstPartyStdioNativeCodecReceipts(repoRoot, "stdio-video");
    const catalog = buildTrustedStdioCatalogV1(repoRoot, { receipts, openTargets: [] }, "stdio-video");
    const ajv = new Ajv({ strict: true });
    ajv.addSchema(schema);
    const validate = ajv.getSchema(`${schema.$id}#/$defs/TrustedStdioVideoCatalogV1`)!;
    expect(validate(catalog)).toBe(true);
    expect(validate({ ...catalog, packageId: "semio:stdio" })).toBe(false);
    const publication = publishTrustedStdioCatalogV1({ repoRoot, outDir: testRoot(), inventory: { receipts, openTargets: [] }, owner: "stdio-video" });
    expect(publication.outPath.endsWith("trusted-stdio-video-catalog.json")).toBe(true);
    expect(createHash("sha256").update(readFileSync(publication.outPath)).digest("hex")).toBe(publication.catalogSha256);
    expect(() => buildTrustedStdioCatalogV1(repoRoot, { receipts, openTargets: [] }, "stdio")).toThrow(/not authored/);
    writeFileSync(projectionPath, JSON.stringify({ ...projection, provider_id: "stdio/native-codecs/v1" }));
    expect(() => loadFirstPartyStdioNativeCodecReceipts(repoRoot, "stdio-video")).toThrow(/identity/);
  });
});

it("binds every committed codec row to its actual protocol source", () => {
  const root = join(import.meta.dirname, "../..");
  const manifest = JSON.parse(readFileSync(join(root, "🔣️.json"), "utf8"));
  const publication = manifest.publications.find((row: { id: string }) => row.id === "stdio-native-codecs");
  const payload = JSON.parse(readFileSync(join(root, publication.source), "utf8"));
  const receipts = loadFirstPartyStdioNativeCodecReceipts();
  const bindings = publication.integrity.filter((row: { pointer: string }) => row.pointer.startsWith("/nativeCodecs/"));
  expect(bindings).toHaveLength(payload.nativeCodecs.length);
  for (const [index, codec] of payload.nativeCodecs.entries()) {
    const receipt = receipts.find(row => row.factoryId === codec.factoryId);
    expect(receipt, codec.factoryId).toBeDefined();
    const matched = bindings.filter((row: { pointer: string }) => row.pointer === `/nativeCodecs/${index}/protocolSourceSha256`);
    expect(matched, codec.factoryId).toHaveLength(1);
    expect(resolve(root, matched[0].path), codec.factoryId).toBe(resolve(receipt!.protocolPath));
    expect(createHash("sha256").update(readFileSync(receipt!.protocolPath)).digest("hex")).toBe(codec.protocolSourceSha256);
  }
});
