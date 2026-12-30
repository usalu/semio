import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import protobuf from "protobufjs/minimal";

const base = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/⚙️codec/✏️op-and-edit-payloads/🫳️projected/";
const load = (name: string) => JSON.parse(readFileSync(new URL(base + name, import.meta.url), "utf8"));

test("protobuf varint and crypto oracle match neutral projected operation frames", () => {
  const schema = load("🧬️.json"), fixture = load("🧫️.json");
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  const assets = JSON.parse(readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🧫️asset-wire.json", import.meta.url), "utf8"));
  expect(fixture.cases.at(-1).seedHex).toBe(assets.cases[0].wireHex);
  for (const row of fixture.cases) {
    const prefix = Buffer.from(protobuf.Writer.create().uint32(2).uint64(row.length).finish());
    const seed = Buffer.from(row.seedHex, "hex"), payload = Buffer.alloc(row.length);
    for (let i = 0; i < payload.length; i++) payload[i] = seed[i % seed.length]!;
    expect(prefix.toString("hex")).toBe(row.prefixHex);
    expect(createHash("sha256").update(prefix).update(payload).digest("hex")).toBe(row.sha256);
  }
});
