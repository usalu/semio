/** 🔒️ Validates the draft Clipboard Original custody wire with AJV and the existing content-address fixture. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { blake3 } from "@noble/hashes/blake3.js";

const read = async relative => JSON.parse(await readFile(new URL(relative, import.meta.url), "utf8"));
const schema = await read("layout-original-clipboard-grants.schema.json");
const law = await read("layout-original-clipboard-custody.json");
const image = await read(law.imageFixture);
const bytes = Buffer.from(image.cases[law.imageCase].dataUrl.split(",")[1], "base64");
const hash = "blake3:" + Buffer.from(blake3(bytes)).toString("hex");
const test = new Ajv({ strict: true }).compile(schema);
const digest = value => String(value).repeat(64);
const op = value => String(value).repeat(16);
const a = { pluginId: "layout", appId: "editor", instanceId: 1, providerId: "browser-profile", documentId: law.source, revision: digest(1), operation: op(1), generation: op(1) };
const b = { ...a, instanceId: 2, documentId: law.destination, revision: digest(2), operation: op(2) };
const source = { kind: "source-granted", leaseId: "issued-source", clipboardGeneration: op(3), fragmentDigest: digest(3), owner: a, originals: [{ sourceLinkId: law.link, address: hash, byteLength: bytes.length, mediaType: "image/png" }] };
const assignment = { sourceLinkId: law.link, destinationLinkId: "destination-link", address: hash };
const destination = { kind: "destination-prepare", clipboardGeneration: source.clipboardGeneration, fragmentDigest: source.fragmentDigest, leaseId: source.leaseId, owner: b, windowId: "layout-blueprint", pageId: "page-1", originals: [assignment] };
const prepared = { kind: "destination-prepared", leaseId: destination.leaseId, custodyId: "issued-destination", owner: b, originals: [assignment] };
const settlement = { custodyId: prepared.custodyId, owner: b };
const committed = { kind: "destination-committed", ...settlement, committedRevision: digest(4) };
const valid = [source, destination, prepared, committed, { kind: "destination-refused", ...settlement }, { kind: "destination-unsettled", ...settlement }];
for (const value of valid) assert.equal(test(value), true, JSON.stringify(test.errors));
const invalid = [
  { ...source, owner: { ...a, revision: undefined } },
  { ...source, originals: [{ ...source.originals[0], address: "sha256:" + digest(5) }] },
  { ...source, originals: [{ ...source.originals[0], byteLength: 0 }] },
  { ...source, originals: [{ ...source.originals[0], byteLength: 67108865 }] },
  { ...destination, owner: { ...b, generation: undefined } },
  { ...destination, originals: [{ sourceLinkId: law.link, address: hash }] },
  { ...prepared, originals: [] },
  { ...committed, kind: "destination-unsettled" },
  { ...committed, committedRevision: undefined },
];
for (const value of invalid) assert.equal(test(value), false, JSON.stringify(value));
console.log(JSON.stringify({ admittedWireShapes: valid.length, rejectedWireShapes: invalid.length }));
