import { expect, test } from "bun:test";
import { sha256 } from "@noble/hashes/sha2.js";
import fixture from "./wgpu-renderer-provenance.json" with { type: "json" };
import { verifyWgpuRendererBytes, type WgpuReady } from "./wgpu-renderer-provenance.ts";

const record: WgpuReady = { version: 1, sourceDigest: "a".repeat(64), sourceRoot: "/held/source", renderer: "/held/renderer", files: fixture.files };
const entries = fixture.entries.map(row => ({ name: row.name, bytes: Buffer.from(row.text) }));

test("renderer ready schema and exact roster reject changed, absent, extra and duplicate bytes", () => {
  for (const entry of entries) expect(Buffer.from(sha256(entry.bytes)).toString("hex")).toBe(record.files[entry.name]);
  expect(() => verifyWgpuRendererBytes(record, entries)).not.toThrow();
  expect(() => verifyWgpuRendererBytes(record, entries.slice(1))).toThrow();
  expect(() => verifyWgpuRendererBytes(record, [...entries, entries[0]!])).toThrow();
  expect(() => verifyWgpuRendererBytes(record, [entries[0]!, { ...entries[1]!, bytes: Buffer.from("changed") }])).toThrow();
  expect(() => verifyWgpuRendererBytes({ ...record, files: { ...record.files, "../escape": "a".repeat(64) } }, entries)).toThrow();
});
