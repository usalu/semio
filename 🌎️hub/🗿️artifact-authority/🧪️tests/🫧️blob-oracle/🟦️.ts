/** 🫧️ Third-party check of the blob CAS fixture: @noble/hashes recomputes every address, Ajv validates the contract and an independent model replays the steps. */
import { blake3 } from "@noble/hashes/blake3.js";
import Ajv from "ajv";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const root = join(import.meta.dir, "../..");
const read = (path: string) => JSON.parse(readFileSync(join(root, path), "utf8"));
const fixture = read("🧪️tests/🧫️fixtures/🫧️artifact-blob-cas/🔣️.json");
const schema = read("🧬️schema/🔣️.json");

type Blob = { name: string; length: number; seed: number; address: string };
type Step = { op: "put" | "get" | "missing"; space: string; blob: string; expect: string; usage: number; addressOf?: string; cancelled?: boolean; read?: boolean; write?: boolean };

const pattern = (length: number, seed: number) => Uint8Array.from({ length }, (_, index) => (index * 31 + Math.floor(index / 251) + seed) % 256);
const address = (bytes: Uint8Array) => Buffer.from(blake3(bytes)).toString("hex");
const named = (name: string): Blob => fixture.blobs.find((blob: Blob) => blob.name === name);

test("the fixture satisfies the blob contract schema", () => {
  const validate = new Ajv({ strict: false }).compile({ $ref: "#/$defs/ArtifactCasBlobContractV1", $defs: schema.$defs });
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
});

test("every address is the BLAKE3 of its bytes", () => {
  for (const blob of fixture.blobs as Blob[]) expect(address(pattern(blob.length, blob.seed))).toBe(blob.address);
});

test("an independent model reaches every outcome and usage", () => {
  const spaces = new Map<string, Map<string, number>>();
  const usage = (space: Map<string, number>) => [...space.values()].reduce((sum, length) => sum + length, 0);
  for (const [index, step] of (fixture.steps as Step[]).entries()) {
    const space = spaces.get(step.space) ?? new Map<string, number>();
    spaces.set(step.space, space);
    const blob = named(step.blob);
    const key = step.addressOf ? named(step.addressOf).address : blob.address;
    const visible = step.read !== false && space.has(key);
    let outcome: string;
    if (step.cancelled) outcome = "cancelled";
    else if (step.op === "get") outcome = visible ? "bytes" : "absent";
    else if (step.op === "missing") outcome = visible ? "held" : "missing";
    else if (step.write === false) outcome = "sync.blob-forbidden";
    else if (blob.length === 0 || blob.length > fixture.limits.maximumBytes) outcome = "sync.blob-size";
    else if (address(pattern(blob.length, blob.seed)) !== key) outcome = "sync.blob-mismatch";
    else if (space.has(key)) outcome = "present";
    else if (usage(space) + blob.length > fixture.quotaBytes) outcome = "sync.storage-full";
    else {
      space.set(key, blob.length);
      outcome = "inserted";
    }
    expect([index, outcome, usage(space)]).toEqual([index, step.expect, step.usage]);
  }
});
