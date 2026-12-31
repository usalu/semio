/** 🧾️ Checks canonical publication facts against Bun's independent SHA-256 implementation. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { createArtifactInventoryV1, verifyArtifactInventoryV1 } from "../🟦️.ts";
import schema from "../🧬️.json" with { type: "json" };
import fixture from "./inventory.json" with { type: "json" };

const hash = (value: string) => new Bun.CryptoHasher("sha256").update(value).digest("hex");
const files = Object.entries(fixture.payload).map(([name, value]) => ({ name, byteLength: Buffer.byteLength(value), sha256: hash(value) }));

test("publisher yields bounded sorted immutable payload facts", () => {
  const receipt = createArtifactInventoryV1(fixture.owner, [...files].reverse());
  expect(new Ajv({ strict: true }).validate(schema, receipt)).toBe(true);
  expect(receipt.files.map(file => file.name)).toEqual(files.map(file => file.name).sort());
  expect(receipt.files).toHaveLength(3);
  expect(receipt).toEqual(createArtifactInventoryV1(fixture.owner, files));
  expect(Object.isFrozen(receipt) && Object.isFrozen(receipt.files) && receipt.files.every(Object.isFrozen)).toBe(true);
  expect(() => createArtifactInventoryV1(fixture.owner, [...files, files[0]!])).toThrow();
  expect(() => createArtifactInventoryV1(fixture.owner, [{ ...files[0]!, name: "../outside" }])).toThrow();
});

test("receipt refuses a different observed generation before any consumer runs", () => {
  const receipt = createArtifactInventoryV1(fixture.owner, files);
  for (const mutation of fixture.mutations) {
    const found = new Map(files.map(file => [file.name, file]));
    let owner = fixture.owner;
    switch (mutation.kind) {
      case "same-size": {
        expect(Buffer.byteLength(mutation.value!)).toBe(found.get(mutation.name)!.byteLength);
        found.set(mutation.name, { ...found.get(mutation.name)!, sha256: hash(mutation.value!) });
        break;
      }
      case "missing": found.delete(mutation.name); break;
      case "extra": found.set(mutation.name, { name: mutation.name, byteLength: 0, sha256: hash("") }); break;
      case "other-owner": owner = mutation.name; break;
    }
    const candidate = [...found.values()];
    const digests = Object.fromEntries(candidate.map(row => [row.name, row.sha256]));
    const sizes = Object.fromEntries(candidate.map(row => [row.name, row.byteLength]));
    let admitted = false;
    if (verifyArtifactInventoryV1(receipt, { owner, files: [...found.keys()], fileDigests: digests, fileBytes: sizes })) admitted = true;
    expect(admitted).toBe(mutation.accepted);
  }
  expect(verifyArtifactInventoryV1(receipt, { owner: fixture.owner, files: files.map(row => row.name) })).toBe(false);
});
