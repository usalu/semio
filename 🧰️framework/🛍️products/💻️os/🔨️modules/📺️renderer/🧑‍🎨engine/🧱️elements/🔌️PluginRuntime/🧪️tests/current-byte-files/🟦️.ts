import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { blake3 } from "@noble/hashes/blake3.js";
import fixture from "../../../../../../🔌️plugin/🧵️instance/📄️docs/📦️archive-byte-references/🧪️current-byte-references.json";
import schema from "../../../../../../🔌️plugin/🧵️instance/🔌️plugin-app-impl/🧬️current-byte-references.json";
import { beginCurrentByteFileReadV1, decodeCurrentByteReferencesV1, parseBrowserDocumentQuery, decodeCurrentByteRange, CURRENT_BYTE_RANGE_MAXIMUM_BYTES } from "@semio-tech/framework/browser-bundle/document-query";
import rangeLaw from "./range.json";
import rangeWire from "../../../../../../🔌️plugin/🧵️instance/🔌️plugin-app-impl/🧪️current-byte-range.json";
import rangeSchema from "../../../../../../🔌️plugin/🧬️schema/current-byte-range.json";

const digest = (bytes: Uint8Array) => Buffer.from(blake3(bytes)).toString("hex");

test("the browser and published schema accept the exact snapshot receipt", () => {
  const ajv = new Ajv2020();
  expect(ajv.compile({ $defs: schema.$defs, $ref: "#/$defs/query" })(fixture.query)).toBe(true);
  expect(ajv.compile({ $defs: schema.$defs, $ref: "#/$defs/receipt" })(fixture.receipt)).toBe(true);
  expect(decodeCurrentByteReferencesV1(fixture.receipt).roots.size).toBe(2);
  const owner = { spaceId: "space", documentId: "document", clientInstanceId: "actor", verifiedSurfaceId: "surface", activationGeneration: "4", surfaceKey: "window", surfaceRevision: 17 };
  for (const payload of [fixture.identityRequest, fixture.rootRequest]) {
    expect(parseBrowserDocumentQuery({ kind: "browser-actor-document-query", owner, sequence: 1, capability: fixture.actorCapability, payload })).toHaveProperty("payload", payload);
  }

  expect(() => decodeCurrentByteReferencesV1({ ...fixture.receipt, generation: "18446744073709551616" })).toThrow();
  expect(() => decodeCurrentByteReferencesV1({ ...fixture.receipt, references: fixture.receipt.references.toReversed() })).toThrow();
  expect(() => decodeCurrentByteReferencesV1({ ...fixture.receipt, references: [fixture.receipt.references[0], fixture.receipt.references[0]] })).toThrow();
});

test("exact current roots are the only reads, and a changed snapshot cannot publish in-flight bytes", async () => {
  const bytes = Uint8Array.from({ length: 31 }, (_, index) => 12 + index);
  const hash = digest(bytes);
  const url = `semio-blob:${hash}:31b`;
  const initial = { ...fixture.receipt, references: [`${hash}:31b`] };
  let receipt = initial, reads = 0, active = true;
  let changed = false;
  const signal = new AbortController().signal;
  await expect(beginCurrentByteFileReadV1(
    async () => JSON.stringify({ ...receipt, references: [] }),
    async () => { throw new Error("a stale authored plan must never read bytes"); },
    { signal, active: () => active },
    "d".repeat(64),
  )).rejects.toThrow("changed");
  const scope = await beginCurrentByteFileReadV1(async (payload, currentSignal) => {
    expect(currentSignal).toBe(signal);
    if (payload === fixture.identityRequest) return JSON.stringify({ ...receipt, references: [] });
    if (payload !== url) return undefined;
    return JSON.stringify(receipt);
  }, async (requested, currentSignal) => {
    expect(requested).toBe(hash);
    expect(currentSignal).toBe(signal);
    reads += 1;
    if (changed) receipt = { ...initial, incarnation: "18" };
    return bytes;
  }, { signal, active: () => active }, initial.revision);
  await expect(scope.read(`semio-blob:${hash}:30b`, 31)).rejects.toThrow("unowned");
  await expect(scope.read(url, 30)).rejects.toThrow("extent");
  expect(reads).toBe(0);
  expect(await scope.read(url, 31)).toEqual(bytes);
  expect(reads).toBe(1);
  changed = true;
  await expect(scope.read(url, 31)).rejects.toThrow("changed");
  await expect(scope.read(url, 31)).rejects.toThrow("changed");
  expect(reads).toBe(2);
  active = false;
  await expect(scope.read(url, 31)).rejects.toThrow("retired");
});

test("a current root authorizes only the requested extent and only while its receipt remains current", async () => {
  const first = new Uint8Array(rangeLaw.chunkBytes).fill(rangeLaw.untouchedFill);
  const second = Uint8Array.from(rangeLaw.tail);
  const branch = Buffer.concat([Buffer.from(digest(first), "hex"), Buffer.from(digest(second), "hex")]);
  const root = digest(branch);
  const reference = `${root}:${first.length + second.length}b`;
  const url = `semio-blob:${reference}`;
  const reads: string[] = [];
  let generation = fixture.receipt.generation;
  let invalidate = false;
  const controller = new AbortController();
  const scope = await beginCurrentByteFileReadV1(async request => {
    if (request === fixture.identityRequest) return JSON.stringify({ ...fixture.identityReceipt, generation });
    if (request !== url) return undefined;
    return JSON.stringify({ ...fixture.rootReceipt, generation, references: [reference] });
  }, async hash => {
    reads.push(hash);
    if (hash === root) return branch;
    if (hash === digest(second)) {
      if (invalidate) generation = "18";
      return second;
    }
    throw new Error("the range must never load the untouched chunk");
  }, { signal: controller.signal, active: () => true }, fixture.receipt.revision);

  const [from, to] = rangeLaw.range;
  await expect(scope.readRange(url, from, to, rangeLaw.maximumBytes - 1)).rejects.toThrow("extent");
  await expect(scope.readRange(url, to, from, rangeLaw.maximumBytes)).rejects.toThrow("extent");
  await expect(scope.readRange(url, from, first.length + second.length + 1, rangeLaw.maximumBytes)).rejects.toThrow("extent");
  await expect(scope.readRange(`semio-blob:${digest(second)}:${second.length}b`, 0, 1, rangeLaw.maximumBytes)).rejects.toThrow("unowned");
  expect(reads).toEqual([]);

  const progress: number[][] = [];
  await expect(scope.readRange(url, from, to, rangeLaw.maximumBytes, (received, total) => progress.push([received, total]))).resolves.toEqual(Uint8Array.from(rangeLaw.expected));
  expect(reads).toEqual([root, digest(second)]);
  expect(progress).toEqual([[rangeLaw.expected.length, rangeLaw.expected.length]]);

  branch.fill(0);
  await expect(scope.readRange(url, from, to, rangeLaw.maximumBytes)).resolves.toEqual(Uint8Array.from(rangeLaw.expected));
  expect(reads).toEqual([root, digest(second), digest(second)]);

  invalidate = true;
  await expect(scope.readRange(url, from, to, rangeLaw.maximumBytes)).rejects.toThrow("changed");
  await expect(scope.readRange(url, from, to, rangeLaw.maximumBytes)).rejects.toThrow("changed");
  expect(reads).toEqual([root, digest(second), digest(second), digest(second)]);
  controller.abort();
  await expect(scope.readRange(url, from, to, rangeLaw.maximumBytes)).rejects.toMatchObject({ name: "AbortError" });
});

test("the verified branch cache evicts older branches without retaining leaf data", async () => {
  const { orders, expectedBranchReads } = rangeLaw.branchCycle;
  const first = new Uint8Array(rangeLaw.chunkBytes).fill(rangeLaw.untouchedFill);
  const firstHash = digest(first);
  const members = [...new Set(orders)].map(index => {
    const tail = Uint8Array.of(...rangeLaw.tail, index);
    const leaf = digest(tail);
    const branch = Buffer.concat([Buffer.from(firstHash, "hex"), Buffer.from(leaf, "hex")]);
    const root = digest(branch);
    return { tail, leaf, branch, root, reference: root + ":" + (first.length + tail.length) + "b" };
  });
  const reads: string[] = [];
  const scope = await beginCurrentByteFileReadV1(async request => {
    if (request === fixture.identityRequest) return JSON.stringify(fixture.identityReceipt);
    const member = members.find(row => request === "semio-blob:" + row.reference);
    return member === undefined ? undefined : JSON.stringify({ ...fixture.rootReceipt, references: [member.reference] });
  }, async hash => {
    reads.push(hash);
    const member = members.find(row => row.leaf === hash || row.root === hash);
    return member?.root === hash ? member.branch : member?.tail;
  }, { signal: new AbortController().signal, active: () => true }, fixture.receipt.revision);
  for (const index of orders) {
    const { reference, tail } = members[index]!;
    await expect(scope.readRange("semio-blob:" + reference, first.length, first.length + tail.length, tail.length)).resolves.toEqual(tail);
  }
  expect(reads.filter(hash => members.some(row => row.root === hash))).toEqual(expectedBranchReads.map(index => members[index]!.root));
  expect(reads.filter(hash => members.some(row => row.leaf === hash))).toEqual(orders.map(index => members[index]!.leaf));
});

test("the WIT range decoder preserves u64 authority and enforces the shared envelope and extent", () => {
  const ajv = new Ajv2020();
  const valid = ajv.compile(rangeSchema);
  const wit = (request: typeof rangeWire.request) => ({
    ...request,
    req: BigInt(request.req),
    operation: BigInt(request.operation),
    generation: BigInt(request.generation),
    offset: BigInt(request.offset),
  });
  const request = wit(rangeWire.request);
  expect(valid(rangeWire.request)).toBe(true);
  expect(rangeSchema.properties.length.maximum).toBe(CURRENT_BYTE_RANGE_MAXIMUM_BYTES);
  expect(decodeCurrentByteRange({ ...request, revision: Uint8Array.from(request.revision) })).toEqual({
    req: request.req, operation: request.operation, generation: request.generation, url: request.url, ...rangeWire.expected,
  });
  for (const patch of rangeWire.invalidEnvelope) {
    const changed = { ...rangeWire.request, ...patch };
    expect(valid(changed)).toBe(false);
    if (patch.req === undefined) expect(decodeCurrentByteRange(wit(changed))).toBeNull();
  }
  for (const patch of rangeWire.invalidExtent) {
    const changed = { ...rangeWire.request, ...patch };
    expect(valid(changed)).toBe(true);
    expect(decodeCurrentByteRange(wit(changed))).toBeNull();
  }
  expect(decodeCurrentByteRange({ ...request, req: Number(request.req) })).toBeNull();
  expect(decodeCurrentByteRange({ ...request, revision: Array(32) })).toBeNull();
  expect(decodeCurrentByteRange({ ...request, untrustedInstance: 1 })).toBeNull();
});
