import { expect, test } from "bun:test";
import { inspectPortableArchiveV1, readArchiveByteReferencesV1 } from "../🟦️.ts";
import { encodeDocumentArchiveBytes, decodeDocumentArchiveBytes, equalDocumentArchives } from "@semio-tech/framework/wire-contracts";
import { blake3 } from "@noble/hashes/blake3.js";
import { BYTE_CONTENT_TREE } from "../../../../../../../🏪️store/📦️blob/🌳️closure/🧱️bytes/🟦️.ts";
import { openPortableArchiveBlobV1, stagePortableArchiveBlobV1 } from "../../../../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🌐️browser/🟦️.ts";
import { writeByteFile, byteLink } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";

import fixture from "./members.json";
import schema from "../📜️member-references-v2.schema.json";
import Ajv from "ajv";

const { archive } = fixture;
const member = archive.members[0]!;
const { reference, owner } = member;
const root = "a".repeat(64), other = "b".repeat(64);
const signal = () => new AbortController().signal;
const query = (response: unknown) => ({ readDecodedState: async (_instance: number, request: unknown) => { expect(request).toEqual({ part: "archive-byte-references-v2" }); return response; } }) as never;
const receipt = () => structuredClone(fixture.receipt);

test("owner-qualified receipt closes the exact member roster", async () => {
  const actual = await readArchiveByteReferencesV1(query(receipt()), 1, archive, signal());
  expect(actual).toEqual([{ root, byteSize: 3 }, { root: other, byteSize: 5 }]);
  const repeated = receipt(); repeated.members[0]!.references.push(root + ":3b");
  expect(await readArchiveByteReferencesV1(query(repeated), 1, archive, signal())).toEqual(actual);
});

test("unknown, missing, reordered, foreign and conflicting member declarations refuse", async () => {
  const invalid = [
    { version: 1, references: [] },
    { ...receipt(), members: [] },
    { ...receipt(), members: [{ ...receipt().members[0], ordinal: 1 }] },
    { ...receipt(), members: [{ ...receipt().members[0], owner: { ...owner, child_id: "other" } }] },
    { ...receipt(), members: [{ ...receipt().members[0], reference: { ...reference, artifact_id: "other" } }] },
    { ...receipt(), members: [{ ...receipt().members[0], references: [root + ":4b"] }] },
    { ...receipt(), members: [{ ...receipt().members[0], references: ["broken"] }] },
    { ...receipt(), extra: true },
  ];
  for (const value of invalid) await expect(readArchiveByteReferencesV1(query(value), 1, archive, signal())).rejects.toThrow();
  const unavailable = { readDecodedState: async () => { throw new Error("unsupported"); } } as never;
  await expect(readArchiveByteReferencesV1(unavailable, 1, archive, signal())).rejects.toThrow();
});

test("inspection loads the exact archive before querying and destroys the instance", async () => {
  const calls: string[] = [];
  const handle = {
    createApp: async () => { calls.push("create"); return 7; },
    loadAppDocumentArchive: async (_id: number, loaded: unknown) => { expect(loaded).toBe(archive); calls.push("load"); },
    readDecodedState: async (_id: number, request: unknown) => { expect(request).toEqual({ part: "archive-byte-references-v2" }); calls.push("query"); return receipt(); },
    destroyApp: async () => { calls.push("destroy"); },
  } as never;
  const app = { id: "block", commands: [{ args: [{ id: "fileReferenceAbove" }] }] } as never;
  expect(await inspectPortableArchiveV1(handle, app, archive, { signal: signal() })).toHaveLength(2);
  expect(calls).toEqual(["create", "load", "query", "destroy"]);
});

test("portable framing retains exact member ownership and verified byte content", async () => {
  const bytes = new TextEncoder().encode("portable model bytes");
  const blobs = new Map<string, Uint8Array>();
  const file = await writeByteFile(bytes.length, async (from, to) => bytes.slice(from, to), async rows => { for (const row of rows) blobs.set(row.hash, row.bytes.slice()); });
  expect(file.root).toBe(Buffer.from(blake3(bytes)).toString("hex"));
  const canonical = encodeDocumentArchiveBytes(archive);
  const roots = [byteLink(file)!];
  const packed = await stagePortableArchiveBlobV1(canonical, roots, BYTE_CONTENT_TREE, async ({ hash }) => blobs.get(hash), { signal: signal() });
  const opened = await openPortableArchiveBlobV1(packed, { signal: signal() });
  expect(opened.archive).toEqual(canonical);
  expect(equalDocumentArchives(decodeDocumentArchiveBytes(opened.archive), archive)).toBe(true);
  const restored = new Map<string, Uint8Array>();
  await opened.restore(roots, BYTE_CONTENT_TREE, { put: async (hash, data) => { restored.set(hash, data); }, get: async hash => restored.get(hash) }, signal());
  expect(restored.get(file.root)).toEqual(bytes);
});

test("declaration order, metadata and total reference work remain bounded", async () => {
  const second = { ...member, ordinal: 1, reference: { ...reference, artifact_id: "kit-2" }, owner: { ...owner, child_id: "kit-2" } };
  const two = { ...archive, members: [member, second] };
  const one = receipt().members[0]!;
  const twoReceipts = [one, { ...one, ordinal: 1, reference: second.reference, owner: second.owner, references: [] }];
  const value = { ...receipt(), members: twoReceipts };
  expect(await readArchiveByteReferencesV1(query(value), 1, two, signal())).toHaveLength(2);
  await expect(readArchiveByteReferencesV1(query({ ...value, members: twoReceipts.toReversed() }), 1, two, signal())).rejects.toThrow();
  const oversized = { ...value, members: [one, { ...twoReceipts[1]!, references: Array(1024).fill(root + ":3b") }] };
  await expect(readArchiveByteReferencesV1(query(oversized), 1, two, signal())).rejects.toThrow();
  const foreignParent = { ...one, owner: { ...owner, parent: { ...owner.parent, artifact_id: "foreign" } } };
  await expect(readArchiveByteReferencesV1(query({ ...receipt(), members: [foreignParent] }), 1, archive, signal())).rejects.toThrow();
});

test("language-neutral receipt follows its independently validated schema", () => {
  const validate = new Ajv().compile(schema);
  expect(validate(receipt())).toBe(true);
  expect(validate({ ...receipt(), version: 1 })).toBe(false);
  expect(validate({ ...receipt(), members: [{ ...receipt().members[0], unexpected: true }] })).toBe(false);
});

test("refusal and cancellation never authorize member roots and destroy the reader", async () => {
  const calls: string[] = [];
  const handle = {
    createApp: async () => { calls.push("create"); return 7; },
    loadAppDocumentArchive: async () => { calls.push("load"); },
    readDecodedState: async () => { calls.push("query"); throw new Error("unsupported"); },
    destroyApp: async () => { calls.push("destroy"); },
  } as never;
  const app = { id: "block", commands: [{ args: [{ id: "fileReferenceAbove" }] }] } as never;
  await expect(inspectPortableArchiveV1(handle, app, archive, { signal: signal() })).rejects.toThrow();
  expect(calls).toEqual(["create", "load", "query", "destroy"]);
  const cancelled = new AbortController(); cancelled.abort(); calls.length = 0;
  await expect(inspectPortableArchiveV1(handle, app, archive, { signal: cancelled.signal })).rejects.toThrow();
  expect(calls).toEqual([]);
});
