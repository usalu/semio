import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { blake3 } from "@noble/hashes/blake3.js";
import fixture from "../../../../../../🔌️plugin/🧵️instance/🔌️plugin-app-impl/🧪️current-byte-references.json";
import schema from "../../../../../../🔌️plugin/🧵️instance/🔌️plugin-app-impl/🧬️current-byte-references.json";
import { parseBrowserDocumentQuery } from "@semio-tech/framework/browser-bundle/document-query";
import { beginCurrentByteFileReadV1, decodeCurrentByteReferencesV1 } from "../../🛰️runtime-singletons/current-byte-files.ts";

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
