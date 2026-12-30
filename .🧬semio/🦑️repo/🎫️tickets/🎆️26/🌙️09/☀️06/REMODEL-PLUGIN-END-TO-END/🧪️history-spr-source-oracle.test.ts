import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import Ajv from "ajv";
import protobuf from "protobufjs/minimal";
import { encodePackValue } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
const base = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔁️replay/🎮️operation/🧬️native/🔗️history/🧪️tests/🧫️fixtures/";
const load = (name:string) => JSON.parse(readFileSync(new URL(base + name, import.meta.url), "utf8"));
test("original history source vectors match the independent Pack and protobuf encoders", () => {
 const law = load("history-spr-source.json"), schema = load("history-spr-source.schema.json");
 expect(new Ajv({ strict: true }).validate(schema, law)).toBe(true);
 for (const row of law.cases) {
  const body = encodePackValue(row.text.repeat(row.repeat));
  const prefix = protobuf.Writer.create().uint32(2).uint64(body.length).finish();
  const frame = Buffer.concat([Buffer.from(prefix),Buffer.from(body)]);
  expect(createHash("sha256").update(frame).digest("hex")).toBe(row.frameSha256);
  if(row.frameHex) expect(frame.toString("hex")).toBe(row.frameHex);
 }
});
