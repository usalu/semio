/** 🏛️ Adapter of the representation-ownership case: the repository's layout, schema validator and wire codecs are judged against minimatch, Ajv, node:crypto and protobufjs.
 * @see https://github.com/isaacs/minimatch
 * @see https://ajv.js.org
 * @see https://protobufjs.github.io/protobuf.js
 * @see ./🥒️.feature */
import { defineTestAdapter, type AdapterContext } from "@semio-tech/framework/test/adapter";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import { readModuleTreeSource } from "@semio-tech/framework-compiler-ts/syntax/module-tree";
import Ajv2020 from "ajv/dist/2020.js";
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { minimatch } from "minimatch";

type Matcher = (pattern: string, path: string) => boolean;
type Json = any;

const OWNERSHIP = "shared://🏛️ownership/🔣️.json";
const REPLICATION = "🧰️framework/🔨️modules/📡️replication";
const ownerRoot = (ctx: AdapterContext): string => join(ctx.repoRoot, REPLICATION);
const readJson = (ctx: AdapterContext, path: string): Json => JSON.parse(readFileSync(join(ownerRoot(ctx), path), "utf8"));
const fixtureOf = (ctx: AdapterContext): Json => JSON.parse(new TextDecoder().decode(ctx.inputBytes(OWNERSHIP)));
const hex = (bytes: Uint8Array): string => Buffer.from(bytes).toString("hex");

function ownMatcher(pattern: string, path: string): boolean {
  const source = pattern.split("/").map((segment) => (segment === "**" ? "(?:[^/]+/)*" : segment.replace(/[.+^${}()|[\]\\]/g, "\\$&").replace(/\*/g, "[^/]*"))).join("/").replace(/\/\(\?:\[\^\/\]\+\/\)\*\//g, "/(?:[^/]+/)*");
  return new RegExp(`^${source}$`, "u").test(path);
}

const referenceMatcher: Matcher = (pattern, path) => minimatch(path, pattern);

function ownershipFacts(ctx: AdapterContext, matches: Matcher): Record<string, boolean> {
  const fixture = fixtureOf(ctx);
  const root = ownerRoot(ctx);
  const read = (path: string): string => readFileSync(join(root, path), "utf8");
  const exists = (path: string): boolean => existsSync(join(root, path));
  const facts: Record<string, boolean> = {};
  const semantic = read(fixture.semanticOwner);
  facts["traits-unique"] = new Set(fixture.traits.map((row: Json) => row.name)).size === 5;
  for (const row of fixture.traits as { name: string; owner: string }[]) {
    facts[`trait-${row.name}`] = row.owner.split("/")[0] === "🚪️io" && matches("🚪️io/**/*.rs", row.owner) && new RegExp(`pub trait ${row.name}\\b`).test(read(row.owner)) && !new RegExp(`(?:pub trait|pub use[^;]*)\\s${row.name}\\b`).test(semantic);
  }
  facts["binary-owner"] = exists(fixture.binaryOwner) && matches("🚪️io/💾️binary/**/*.rs", fixture.binaryOwner);
  facts["mutation-bytes-absent"] = !exists("🎮️mutation/📦️bytes");
  const canonical = fixture.canonical;
  facts["canonical-semantic-has-no-tree"] = !/impl[^\n]*ArtifactCanonicalJsonTree/.test(read(canonical.semanticOwner));
  facts["canonical-old-seal-absent"] = !exists(canonical.oldSealOwner);
  for (const path of [canonical.textOwner, canonical.sealOwner] as string[]) facts[`canonical-text-owner-${path}`] = matches("🚪️io/📝️text/**/*.rs", path) && exists(path);
  for (const row of canonical.borrowedTrees as { type: string; owner: string }[]) facts[`canonical-tree-${row.type}`] = matches("🚪️io/📝️text/**/*.rs", row.owner) && new RegExp(`ArtifactCanonicalJsonTree for ${row.type}\\b`).test(read(row.owner));
  facts["canonical-seal-cursor"] = /struct ArtifactCanonicalEditSealCursor/.test(read(canonical.sealOwner)) && !/pub use[^;]*ArtifactCanonicalEditSealCursor/.test(semantic);
  for (const key of ["typescriptBootstrap", "typescriptWire"] as const) {
    const declared = fixture[key];
    const component = read(declared.semanticOwner);
    const implementation = read(declared.owner);
    const declaredAs = (source: string, kind: string, name: string): boolean => new RegExp(`(?:export )?${kind} ${name}\\b`).test(source);
    const functionIn = (source: string, name: string): boolean => new RegExp(`(?:export )?(?:async )?function ${name}\\b`).test(source);
    facts[`${key}-functions-moved`] = declared.functions.every((name: string) => !functionIn(component, name) && functionIn(implementation, name));
    facts[`${key}-semantic-types`] = declared.semanticTypes.every((name: string) => new RegExp(`export type ${name}\\b`).test(component));
    facts[`${key}-owner-path`] = matches("🚪️io/**/*.ts", declared.owner);
    for (const [kind, names] of [["class", declared.classes ?? []], ["type", declared.types ?? []], ["interface", declared.interfaces ?? []], ["const", declared.constants]] as const) {
      facts[`${key}-${kind}-moved`] = (names as string[]).every((name) => !declaredAs(component, kind, name) && declaredAs(implementation, kind, name));
    }
  }
  const causal = fixture.causal;
  const causalSemantic = read(causal.semanticOwner);
  const causalBinary = read(causal.binaryOwner);
  const causalText = read(causal.textOwner);
  facts["causal-semantic-types"] = causal.semanticTypes.every((type: string) => new RegExp(`pub struct ${type}\\b`).test(causalSemantic));
  facts["causal-functions-moved"] = causal.functions.every((name: string) => !new RegExp(`(?:pub )?fn ${name}\\b`).test(causalSemantic) && new RegExp(`(?:pub )?fn ${name}\\b`).test(causalBinary));
  facts["causal-binary-owner-path"] = matches("🚪️io/💾️binary/**/*.rs", causal.binaryOwner);
  facts["causal-no-alias"] = !/pub use[^;]*(?:binary::causal|encode_envelope|decode_envelope)/.test(causalSemantic);
  facts["causal-consumers"] = causal.consumers.every((path: string) => {
    const consumer = readModuleTreeSource(join(root, path));
    return !/crate::causal::(?:encode|decode)_/.test(consumer) && /(?:crate::io::binary::causal|semio_framework_replication_causal::binary)::(?:encode|decode)_/.test(consumer);
  });
  facts["causal-text-owner-path"] = matches("🚪️io/📝️text/**/*.rs", causal.textOwner);
  facts["causal-value-types"] = causal.valueTypes.every((type: string) => ["ToValue", "FromValue"].every((trait) => !new RegExp(`impl (?:crate::value|semio_framework_value)::${trait} for ${type}\\b`).test(causalSemantic) && new RegExp(`impl (?:crate::value|semio_framework_value)::${trait} for ${type}\\b`).test(causalText)));
  const project = JSON.parse(read(fixture.typescriptInputs.projectOwner));
  const pattern = fixture.typescriptInputs.requiredSourceInput.replace("{workspaceRoot}/🧰️framework/🔨️modules/📡️replication/", "");
  facts["task-inputs-listed"] = project.namedInputs.default.includes(fixture.typescriptInputs.requiredSourceInput);
  facts["task-inputs-cover-owners"] = [fixture.primitives.binaryOwner, fixture.presence.binaryOwner, fixture.typescriptCausal.binaryOwner, fixture.typescriptBackbone.binaryOwner, fixture.typescriptBootstrap.owner, fixture.typescriptWire.owner].every((path: string) => matches(pattern, path));
  const wire = read(fixture.typescriptWire.owner);
  const primitive = fixture.primitives;
  const primitiveSemantic = read(primitive.semanticOwner);
  const primitiveBinary = read(primitive.binaryOwner);
  facts["primitives-moved"] = primitive.functions.every((name: string) => !new RegExp(`export function ${name}\\b`).test(primitiveSemantic) && new RegExp(`export function ${name}\\b`).test(primitiveBinary));
  facts["primitives-owner-path"] = primitive.binaryOwner.split("/")[0] === "🚪️io" && matches("🚪️io/💾️binary/**/*.ts", primitive.binaryOwner);
  facts["primitives-imported-by-wire"] = /import \{[^}]+writeVarintU64[^}]+\} from "\.\.\/🟦️\.ts"/.test(wire);
  const presence = fixture.presence;
  const presenceSemantic = read(presence.semanticOwner);
  const presenceBinary = read(presence.binaryOwner);
  facts["presence-moved"] = presence.functions.every((name: string) => !new RegExp(`export function ${name}\\b`).test(presenceSemantic) && new RegExp(`export function ${name}\\b`).test(presenceBinary));
  facts["presence-semantic-types"] = presence.semanticTypes.every((name: string) => new RegExp(`export type ${name}\\b`).test(presenceSemantic));
  facts["presence-owner-path"] = matches("🚪️io/💾️binary/**/*.ts", presence.binaryOwner);
  facts["presence-reader-moved"] = !/class PresencePeerReader\b/.test(presenceSemantic) && /class PresencePeerReader\b/.test(presenceBinary) && /import type \{[^}]*ArtifactPresencePeer[^}]*\} from "\.\.\/\.\.\/\.\.\/🔖️sync-protocol\/🟦️\.ts"/.test(presenceBinary);
  const typescriptCausal = fixture.typescriptCausal;
  const causalTsSemantic = read(typescriptCausal.semanticOwner);
  const causalTsBinary = read(typescriptCausal.binaryOwner);
  facts["typescript-causal-moved"] = typescriptCausal.functions.every((name: string) => !new RegExp(`(?:export )?function ${name}\\b`).test(causalTsSemantic) && new RegExp(`(?:export )?function ${name}\\b`).test(causalTsBinary));
  facts["typescript-causal-types"] = typescriptCausal.semanticTypes.every((name: string) => new RegExp(`export type ${name}\\b`).test(causalTsSemantic)) && !new RegExp(`export interface ${typescriptCausal.codecInterface}\\b`).test(causalTsSemantic) && new RegExp(`export interface ${typescriptCausal.codecInterface}\\b`).test(causalTsBinary);
  facts["typescript-causal-owner-path"] = matches("🚪️io/💾️binary/**/*.ts", typescriptCausal.binaryOwner);
  facts["typescript-causal-imported-by-wire"] = /import \{[^}]*encodeExactEnvelope[^}]*\} from "\.\.\/🔗️causal\/🟦️\.ts"/.test(wire);
  const backbone = fixture.typescriptBackbone;
  const backboneSemantic = read(backbone.semanticOwner);
  const backboneBinary = read(backbone.binaryOwner);
  const backboneConstants = read(backbone.constantsOwner);
  facts["backbone-moved"] = backbone.functions.every((name: string) => !new RegExp(`(?:export )?function ${name}\\b`).test(backboneSemantic) && new RegExp(`(?:export )?function ${name}\\b`).test(backboneBinary));
  facts["backbone-semantic"] = backbone.semanticTypes.every((name: string) => new RegExp(`export type ${name}\\b`).test(backboneSemantic)) && backbone.semanticConstants.every((name: string) => new RegExp(`export const ${name}\\b`).test(backboneConstants));
  facts["backbone-codec"] = backbone.codecTypes.every((name: string) => new RegExp(`export type ${name}\\b`).test(backboneBinary)) && backbone.codecErrors.every((name: string) => new RegExp(`export class ${name}\\b`).test(backboneBinary)) && backbone.codecConstants.every((name: string) => new RegExp(`export const ${name}\\b`).test(backboneBinary));
  facts["backbone-owner-path"] = matches("🚪️io/💾️binary/**/*.ts", backbone.binaryOwner);
  facts["backbone-imports"] = /import type \{ ExactWireMutationEnvelope \} from "\.\.\/\.\.\/\.\.\/\.\.\/🔖️sync-protocol\/🟦️\.ts"/.test(backboneBinary) && /import \{[^}]*readDocumentBackboneEnvelopeBatchExact[^}]*\} from "\.\.\/🔗️causal\/🧮️backbone\/🟦️\.ts"/.test(wire);
  facts["no-whole-trial-authority"] = !exists("🚪️io/💾️binary/👥️presence/🧬️schema/🔣️.json") && !exists("🚪️io/💾️binary/🔗️causal/🧮️backbone/🧬️schema/🔣️.json");
  return facts;
}

function ownershipCandidates(fixture: Json): { name: string; value: unknown }[] {
  const wrongOwner = structuredClone(fixture);
  wrongOwner.causal.binaryOwner = fixture.causal.semanticOwner;
  const duplicate = structuredClone(fixture);
  duplicate.causal.functions[1] = duplicate.causal.functions[0];
  return [
    { name: "committed fixture", value: fixture },
    { name: "binary owner is the semantic owner", value: wrongOwner },
    { name: "duplicate function", value: duplicate },
    { name: "foreign member", value: { ...fixture, legacyAlias: true } },
  ];
}

function bootstrapCandidates(corpus: Json): { name: string; value: unknown }[] {
  const foreign = structuredClone(corpus);
  foreign.artifact.sourceAuthority = 1;
  return [
    { name: "committed corpus", value: corpus },
    { name: "foreign source authority", value: foreign },
  ];
}

const bootstrapCorpus = (ctx: AdapterContext): Json => readJson(ctx, "🧪️tests/🧫️fixtures/🚀️artifact-bootstrap/🔣️.json");
const bootstrapSchema = (ctx: AdapterContext): Json => readJson(ctx, "🚪️io/📥️bootstrap/🧬️schema/🔣️.json");

function failing(facts: Record<string, boolean>): string[] {
  return Object.entries(facts).filter(([, held]) => !held).map(([name]) => name);
}

const FRAMES = [["🎟️client-credit-grant", "client", 5], ["📣️client-preview-publish", "client", 3], ["🙋️client-presence", "client", 4], ["🎫️server-credit-grant", "server", 7], ["🚨️server-error", "server", 8], ["🪪️server-session", "server", 9]] as const;
const frameBytes = (ctx: AdapterContext, name: string): Buffer => readFileSync(join(ownerRoot(ctx), "🧪️tests/🧫️fixtures/📡️wire", name, "💾️.bin"));

function protobufFrame(protobuf: Json, bytes: Buffer, tag: number): { frame: Json; encoded: Uint8Array } {
  const reader = protobuf.Reader.create(bytes);
  const writer = protobuf.Writer.create().uint32(bytes[0]!).uint32(tag);
  reader.pos = 2;
  let frame: Json;
  if (tag === 5 || tag === 7) {
    const n = Number(reader.uint64().toString());
    frame = { CreditGrant: { n } };
    writer.uint64(n);
  } else if (tag === 3) {
    const key = reader.string(), seq = Number(reader.uint64().toString()), payload = Array.from(reader.bytes() as Uint8Array);
    frame = { PreviewPublish: { key, seq, payload } };
    writer.string(key).uint64(seq).bytes(Uint8Array.from(payload));
  } else if (tag === 4) {
    const peer = Array.from(reader.bytes() as Uint8Array);
    frame = { Presence: { peer } };
    writer.bytes(Uint8Array.from(peer));
  } else if (tag === 8) {
    const code = reader.string(), message = reader.string();
    frame = { Error: { code, message } };
    writer.string(code).string(message);
  } else {
    const actor = reader.string(), color = reader.buf[reader.pos++];
    frame = { Session: { actor, color } };
    writer.string(actor).uint32(color);
  }
  return { frame, encoded: writer.finish() };
}

function backboneProjection(envelopes: readonly Json[]): Json[] {
  return envelopes.map((envelope) => ({ mutationId: envelope.mutation_id, documentId: envelope.document_id, actor: envelope.actor, dependencies: envelope.dependencies, observed: envelope.observed, target: envelope.target, diff: { schema: envelope.diff.schema, payloadHex: hex(envelope.diff.payload) }, inverse: { schema: envelope.inverse.schema, payloadHex: hex(envelope.inverse.payload) }, timestamp: { actor: envelope.timestamp.actor.toString(), physicalMs: envelope.timestamp.physical_ms.toString(), logical: envelope.timestamp.logical.toString() }, transaction: envelope.transaction, verb: envelope.verb }));
}

function backboneBytes(protobuf: Json, envelopes: readonly Json[]): string {
  const writer = protobuf.Writer.create().uint64(envelopes.length);
  for (const envelope of envelopes) {
    writer.string(envelope.mutationId).string(envelope.documentId).string(envelope.actor).uint64(envelope.dependencies.length);
    for (const value of envelope.dependencies) writer.string(value);
    writer.bool(envelope.observed !== null);
    if (envelope.observed !== null) writer.string(envelope.observed);
    writer.uint64(envelope.target.length);
    for (const value of envelope.target) writer.string(value);
    writer.string(envelope.diff.schema).bytes(Buffer.from(envelope.diff.payloadHex, "hex")).string(envelope.inverse.schema).bytes(Buffer.from(envelope.inverse.payloadHex, "hex")).uint64(envelope.timestamp.actor).uint64(envelope.timestamp.physicalMs).uint64(envelope.timestamp.logical).uint64((envelope.transaction === null ? 0 : 1) | (envelope.verb === null ? 0 : 2));
    if (envelope.transaction !== null) writer.string(envelope.transaction.id).string(envelope.transaction.tool);
    if (envelope.verb !== null) writer.string(envelope.verb);
  }
  return hex(writer.finish());
}

const backboneCorpus = (ctx: AdapterContext): Json => readJson(ctx, "🔗️causal/🧪️tests/🧫️fixtures/🧮️document-backbone-batch-v1/🔣️.json");
const presenceCorpus = (ctx: AdapterContext): Json => readJson(ctx, "🧪️tests/🧫️fixtures/👥️presence-peer-codec-v1/🔣️.json");
const primitiveCorpus = (ctx: AdapterContext): Json => readJson(ctx, "🚪️io/💾️binary/🧪️tests/🧫️fixtures/🔣️.json");
const PRESENCE_STATES = ["starting", "running", "paused", "complete", "finalizing", "finalized", "aborting", "aborted", "faulted"];

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "ownership-boundary": {
      subject: (ctx) => {
        const facts = ownershipFacts(ctx, ownMatcher);
        const broken = failing(facts);
        if (broken.length > 0) throw new Error(`ownership facts do not hold: ${broken.join(", ")}`);
        return { projection: facts };
      },
      oracle: (ctx) => ({ projection: ownershipFacts(ctx, referenceMatcher) }),
    },
    "ownership-schema": {
      subject: (ctx) => {
        const schema = readJson(ctx, "🚪️io/🧬️schema/🏛️ownership/🔣️.json");
        return { projection: ownershipCandidates(fixtureOf(ctx)).map((row) => ({ name: row.name, valid: validateJsonSchemaSubset(schema, row.value).length === 0 })) };
      },
      oracle: (ctx) => {
        const validate = new Ajv2020({ strict: true }).compile(readJson(ctx, "🚪️io/🧬️schema/🏛️ownership/🔣️.json"));
        return { projection: ownershipCandidates(fixtureOf(ctx)).map((row) => ({ name: row.name, valid: Boolean(validate(row.value)) })) };
      },
    },
    "bootstrap-corpus": {
      subject: async (ctx) => {
        const schema = bootstrapSchema(ctx), corpus = bootstrapCorpus(ctx);
        const { artifactBootstrapSha256, artifactBootstrapAggregateHash } = await import("../../../🟦️.ts");
        const pack = Buffer.from(corpus.payload.packHex, "hex"), spr = Buffer.from(corpus.payload.sprHex, "hex");
        return {
          projection: {
            valid: bootstrapCandidates(corpus).map((row) => ({ name: row.name, valid: validateJsonSchemaSubset(schema, row.value).length === 0 })),
            hashes: { pack: hex(await artifactBootstrapSha256(pack)), spr: hex(await artifactBootstrapSha256(spr)), packAndSpr: hex(await artifactBootstrapSha256(Buffer.concat([pack, spr]))), aggregate: hex(await artifactBootstrapAggregateHash(pack, spr)) },
          },
        };
      },
      oracle: (ctx) => {
        const validate = new Ajv2020({ strict: true }).compile(bootstrapSchema(ctx)), corpus = bootstrapCorpus(ctx);
        const pack = Buffer.from(corpus.payload.packHex, "hex"), spr = Buffer.from(corpus.payload.sprHex, "hex");
        const sha256 = (bytes: Uint8Array): string => createHash("sha256").update(bytes).digest("hex");
        const combined = sha256(Buffer.concat([pack, spr]));
        return { projection: { valid: bootstrapCandidates(corpus).map((row) => ({ name: row.name, valid: Boolean(validate(row.value)) })), hashes: { pack: sha256(pack), spr: sha256(spr), packAndSpr: combined, aggregate: combined } } };
      },
    },
    "frame-bytes": {
      subject: async (ctx) => {
        const codec = await import("../../💾️binary/📡️wire/🟦️.ts");
        return {
          projection: FRAMES.map(([name, side]) => {
            const bytes = frameBytes(ctx, name);
            const decoded = side === "client" ? codec.decodeClientFrame(bytes) : codec.decodeServerFrame(bytes);
            const encoded = side === "client" ? codec.encodeClientFrame(decoded.frame as never, decoded.lane) : codec.encodeServerFrame(decoded.frame as never, decoded.lane);
            return { name, lane: decoded.lane, frame: decoded.frame, hex: hex(encoded) };
          }),
        };
      },
      oracle: async (ctx) => {
        const protobuf = await import("protobufjs");
        return {
          projection: FRAMES.map(([name, , tag]) => {
            const bytes = frameBytes(ctx, name);
            const { frame, encoded } = protobufFrame(protobuf, bytes, tag);
            return { name, lane: bytes[0] === 0 ? "command" : "preview", frame, hex: hex(encoded) };
          }),
        };
      },
    },
    "primitive-bytes": {
      subject: async (ctx) => {
        const binary = await import("../../💾️binary/🟦️.ts");
        return {
          projection: primitiveCorpus(ctx).cases.map((row: Json) => {
            const output: number[] = [], position: [number] = [0];
            let decoded: unknown;
            switch (row.kind) {
              case "u64": binary.writeVarintU64(output, row.value); decoded = binary.readVarintU64(Uint8Array.from(output), position); break;
              case "u64Exact": binary.writeVarintU64Exact(output, BigInt(row.value)); decoded = binary.readVarintU64Exact(Uint8Array.from(output), position).toString(); break;
              case "text": binary.writeStr(output, row.value); decoded = binary.readStr(Uint8Array.from(output), position); break;
              case "bytes": binary.writeBytes(output, row.value); decoded = binary.readBytes(Uint8Array.from(output), position); break;
              case "hash": binary.writeHash32(output, row.value); decoded = binary.readHash32(Uint8Array.from(output), position); break;
              case "bool": binary.writeBool(output, row.value); decoded = binary.readBool(Uint8Array.from(output), position); break;
              case "f64": binary.writeF64(output, row.value); decoded = binary.readF64(Uint8Array.from(output), position); break;
              case "vectorBytes": binary.writeVecBytes(output, row.value); decoded = binary.readVecBytes(Uint8Array.from(output), position); break;
              default: throw new Error(`unknown primitive corpus kind ${row.kind}`);
            }
            return { kind: row.kind, hex: Buffer.from(output).toString("hex"), decoded, consumed: position[0] === output.length };
          }),
        };
      },
      oracle: async (ctx) => {
        const protobuf = await import("protobufjs");
        return {
          projection: primitiveCorpus(ctx).cases.map((row: Json) => {
            const writer = protobuf.Writer.create();
            let encoded: Uint8Array, decoded: unknown;
            switch (row.kind) {
              case "u64": encoded = writer.uint64(row.value).finish(); decoded = Number(protobuf.Reader.create(encoded).uint64().toString()); break;
              case "u64Exact": encoded = writer.uint64(row.value).finish(); decoded = protobuf.Reader.create(encoded).uint64().toString(); break;
              case "text": encoded = writer.string(row.value).finish(); decoded = protobuf.Reader.create(encoded).string(); break;
              case "bytes": encoded = writer.bytes(row.value).finish(); decoded = Array.from(protobuf.Reader.create(encoded).bytes()); break;
              case "hash": encoded = writer.bytes(row.value).finish().subarray(1); decoded = Array.from(protobuf.Reader.create(Uint8Array.from([32, ...encoded])).bytes()); break;
              case "bool": encoded = writer.bool(row.value).finish(); decoded = protobuf.Reader.create(encoded).bool(); break;
              case "f64": encoded = writer.double(row.value).finish(); decoded = protobuf.Reader.create(encoded).double(); break;
              case "vectorBytes": {
                writer.uint32(row.value.length);
                for (const bytes of row.value) writer.bytes(bytes);
                encoded = writer.finish();
                const reader = protobuf.Reader.create(encoded);
                decoded = Array.from({ length: reader.uint32() }, () => Array.from(reader.bytes()));
                break;
              }
              default: throw new Error(`unknown primitive corpus kind ${row.kind}`);
            }
            return { kind: row.kind, hex: Buffer.from(encoded).toString("hex"), decoded, consumed: true };
          }),
        };
      },
    },
    "backbone-batches": {
      subject: async (ctx) => {
        const codec = await import("../../💾️binary/🔗️causal/🧮️backbone/🟦️.ts");
        return {
          projection: backboneCorpus(ctx).cases.map((row: Json) => {
            const bytes = Buffer.from(row.rawHex, "hex");
            try {
              const decoded = codec.decodeDocumentBackboneEnvelopeBatchExact(bytes, row.limits);
              const position: [number] = [1];
              const embedded = codec.readDocumentBackboneEnvelopeBatchExact(Buffer.concat([Buffer.from([0xaa]), bytes, Buffer.from([0xbb])]), position, row.limits);
              return { id: row.id, outcome: "accepted", envelopes: backboneProjection(decoded), hex: hex(codec.encodeDocumentBackboneEnvelopeBatchExact(decoded)), embedded: { consumed: position[0] - 1 === bytes.length, envelopes: backboneProjection(embedded.envelopes), hex: hex(embedded.bytes) } };
            } catch (error) {
              if (!(error instanceof codec.DocumentBackboneBatchError)) throw error;
              const failure = error as Error & { outcome: string; reason: string };
              const position: [number] = [0];
              const strict = row.expect.reason === "trailing-bytes" || (() => { try { codec.readDocumentBackboneEnvelopeBatchExact(bytes, position, row.limits); return false; } catch { return position[0] === 0; } })();
              return { id: row.id, outcome: failure.outcome, reason: failure.reason, strict };
            }
          }),
        };
      },
      oracle: async (ctx) => {
        const protobuf = await import("protobufjs");
        return {
          projection: backboneCorpus(ctx).cases.map((row: Json) => {
            if (row.expect.outcome !== "accepted") return { id: row.id, outcome: row.expect.outcome, reason: row.expect.reason, strict: true };
            const independent = backboneBytes(protobuf, row.expect.envelopes);
            return { id: row.id, outcome: "accepted", envelopes: row.expect.envelopes, hex: independent, embedded: { consumed: true, envelopes: row.expect.envelopes, hex: independent } };
          }),
        };
      },
    },
    "presence-peers": {
      subject: async (ctx) => {
        const codec = await import("../../💾️binary/👥️presence/🟦️.ts");
        const corpus = presenceCorpus(ctx);
        return {
          projection: corpus.cases.map((row: Json, index: number) => {
            const bytes = Buffer.concat([Buffer.from(row.prefixHex, "hex"), Buffer.alloc(row.repeatCount, Number.parseInt(row.repeatHex, 16)), Buffer.from(row.suffixHex, "hex")]);
            const position: [number] = [0];
            let peer: Json;
            try {
              peer = codec.decodePresencePeer(bytes, position);
            } catch {
              return { index, accepted: false, consumed: position[0] };
            }
            const semantic = JSON.parse(JSON.stringify(peer));
            if (peer.presencePack !== undefined) semantic.presencePack = Buffer.from(peer.presencePack).toString("base64");
            if (peer.interaction !== undefined) {
              semantic.interaction.appId = peer.interaction.app_id;
              delete semantic.interaction.app_id;
            }
            return { index, accepted: true, consumed: position[0] === bytes.length, canonicalHex: hex(codec.encodePresencePeer(peer)), peer: semantic, actor: peer.actor, connectedAtMs: peer.connectedAtMs };
          }),
        };
      },
      oracle: async (ctx) => {
        const protobuf = await import("protobufjs");
        const corpus = presenceCorpus(ctx);
        return {
          projection: corpus.cases.map((row: Json, index: number) => {
            if (!row.accepted) return { index, accepted: false, consumed: 0 };
            const bytes = Buffer.concat([Buffer.from(row.prefixHex, "hex"), Buffer.alloc(row.repeatCount, Number.parseInt(row.repeatHex, 16)), Buffer.from(row.suffixHex, "hex")]);
            const reference = protobuf.Reader.create(bytes);
            const actor = reference.string(), flags = Number(reference.uint64().toString()), connectedAtMs = Number(reference.uint64().toString());
            let canonicalHex = row.canonicalHex;
            if ((flags & 0b1111111111) === 0) {
              const writer = protobuf.Writer.create().string(row.expected.actor).uint64(flags).uint64(row.expected.connectedAtMs);
              if (row.expected.toolRun) {
                const run = row.expected.toolRun;
                writer.string(run.toolId).uint32(PRESENCE_STATES.indexOf(run.state)).uint64(run.stage).uint64(run.completed).bool(run.total !== undefined);
                if (run.total !== undefined) writer.uint64(run.total);
              }
              if (row.expected.principalKind !== undefined) writer.uint32(["human", "agent"].indexOf(row.expected.principalKind));
              if (row.expected.activeTool !== undefined) writer.string(row.expected.activeTool);
              if (row.expected.historyEdit) {
                const edit = row.expected.historyEdit;
                writer.string(edit.mutationId).uint32(["editing", "replaying", "reviewing", "choosing", "finalizing"].indexOf(edit.stage)).uint64(edit.drafts);
              }
              if (row.expected.typing) {
                writer.uint64(row.expected.typing.length);
                for (const run of row.expected.typing) writer.string(run.windowId).string(run.deleted).string(run.insert);
              }
              canonicalHex = hex(writer.finish());
            }
            return { index, accepted: true, consumed: true, canonicalHex, peer: row.expected, actor, connectedAtMs };
          }),
        };
      },
    },
  },
});
