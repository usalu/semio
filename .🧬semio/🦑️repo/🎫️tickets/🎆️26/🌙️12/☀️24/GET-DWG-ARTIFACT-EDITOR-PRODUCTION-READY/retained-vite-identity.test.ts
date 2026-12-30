import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import Ajv from "ajv";
import { sha256 } from "@noble/hashes/sha2.js";
import { bytesToHex } from "@noble/hashes/utils.js";
import fixture from "./retained-vite-identity.json";
import schema from "./retained-vite-identity.schema.json";

const digest = (base64: string) => createHash("sha256").update(Buffer.from(base64, "base64")).digest("hex");
const roster = (files: readonly { name: string; sha256: string }[]) => new Map(files.map(file => [file.name, file.sha256]));

test("neutral retained identity cases have a valid fixture and independently verified bytes", () => {
  const validate = new Ajv({ strict: true }).compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  for (const row of [fixture.identity, ...fixture.cases]) {
    expect(new Set(row.files.map(file => file.name)).size).toBe(row.files.length);
    for (const file of row.files) {
      const independent = bytesToHex(sha256(Buffer.from(file.base64, "base64")));
      expect(digest(file.base64), file.name).toBe(file.sha256);
      expect(independent, file.name).toBe(file.sha256);
    }
  }
});

test("neutral retained identity cases specify owner, mode and exact admitted roster", () => {
  const expected = roster(fixture.identity.files);
  for (const row of fixture.cases) {
    const actual = roster(row.files);
    const matches = row.owner === fixture.identity.owner && row.mode === fixture.identity.mode && actual.size === expected.size && [...expected].every(([name, hash]) => actual.get(name) === hash);
    expect(matches, row.name).toBe(row.matches);
  }
});

test("existing portable inventory encoding binds exact names, bytes and digests", () => {
  for (const row of [fixture.identity, ...fixture.cases]) {
    const files = row.files.map(({ name, sha256, bytes }) => ({ name, sha256, bytes })).sort((a, b) => Buffer.compare(Buffer.from(a.name), Buffer.from(b.name)));
    const encoded = Buffer.from(JSON.stringify({ version: 1, files }));
    expect(createHash("sha256").update(encoded).digest("hex"), row.owner).toBe(row.inventorySha256);
    expect(bytesToHex(sha256(encoded)), row.owner).toBe(row.inventorySha256);
    for (const file of row.files) expect(Buffer.from(file.base64, "base64").length).toBe(file.bytes);
  }
  for (const row of fixture.cases) {
    const matches = row.owner === fixture.identity.owner && row.mode === fixture.identity.mode && row.inventorySha256 === fixture.identity.inventorySha256;
    expect(matches, row.name).toBe(row.matches);
  }
});

test("inventory ordering compares UTF-8 bytes across BMP and astral names", () => {
  const names = ["assets/𐀀.js", "assets/.js"];
  expect([...names].sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)))).toEqual(["assets/.js", "assets/𐀀.js"]);
  expect([...names].sort()).not.toEqual([...names].sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b))));
});

test("existing inventory owner matches every independently authored witness", async () => {
  const { captureWasmPackageInventoryV1 } = await import(process.cwd() + "/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/📋️inventory/🟦️.ts");
  const control = { signal: new AbortController().signal, remainingMilliseconds: () => 60000, publish: async () => {}, yieldContinuation: async () => {} };
  for (const row of [fixture.identity, ...fixture.cases]) {
    const files = row.files.map(({ name, sha256, bytes }) => ({ name, sha256, bytes }));
    expect((await captureWasmPackageInventoryV1(files, control)).sha256).toBe(row.inventorySha256);
  }
});
