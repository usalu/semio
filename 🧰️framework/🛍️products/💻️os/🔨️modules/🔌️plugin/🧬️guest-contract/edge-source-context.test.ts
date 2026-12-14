import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./edge-source-context.schema.json" with { type: "json" };
import value from "./edge-source-context.json" with { type: "json" };
import wire from "./edge-source-context-wire.json" with { type: "json" };
test("trusted edge context has closed source identity and both pair hashes", () => {
  const valid = new Ajv({ strict: true }).compile(schema);
  expect(valid(value)).toBe(true);
  expect(valid({ ...value, documentId: "" })).toBe(false);
  expect(valid({ ...value, sprSha256: "x" })).toBe(false);
  expect(valid({ ...value, authorityGeneration: -1 })).toBe(false);
  expect(valid({ ...value, extra: true })).toBe(false);
});

test("trusted context wire has canonical bounded field order", () => {
  const parts: Buffer[] = [Buffer.from("SQH1")];
  const text = (value: string) => { const bytes=Buffer.from(value); const size=Buffer.alloc(2); size.writeUInt16BE(bytes.length); parts.push(size,bytes); };
  const number = (value: number) => { const bytes=Buffer.alloc(8); bytes.writeBigUInt64BE(BigInt(value)); parts.push(bytes); };
  for (const field of [value.spaceId,value.documentId,value.dbDocumentId,value.actor,value.operationId]) text(field);
  number(value.authorityGeneration); number(value.headSeq); number(value.commitSeq); parts.push(Buffer.from(value.chainHash,"hex")); number(value.epoch); parts.push(Buffer.from([0]));
  parts.push(Buffer.from(value.packSha256,"hex"),Buffer.from(value.sprSha256,"hex"));
  expect(Buffer.concat(parts).toString("hex")).toBe(wire.hex);
});
