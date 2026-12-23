/** 🪡️ The sized canonical walk against its neutral vectors, its varints against protobufjs (protobuf varints are LEB128). */
import { expect, test } from "bun:test";
import protobuf from "protobufjs/minimal.js";
import { type ByteSink, encodeSized, matchesEncoding } from "../../🟦️.ts";
import law from "./🔣️.json";

const hex = (bytes: Uint8Array): string => Buffer.from(bytes).toString("hex");

test("a varint is written as protobufjs writes it, from a number or a bigint", () => {
  for (const { value, hex: expected } of law.varints) {
    expect(hex(encodeSized((out) => out.varint(BigInt(value))))).toBe(expected);
    if (Number.isSafeInteger(Number(value))) expect(hex(encodeSized((out) => out.varint(Number(value))))).toBe(expected);
    const wide = BigInt.asIntN(64, BigInt(value));
    const oracle = protobuf.Writer.create().uint64({ low: Number(BigInt.asIntN(32, wide)), high: Number(BigInt.asIntN(32, wide >> 32n)), unsigned: true } as never).finish();
    expect(hex(oracle)).toBe(expected);
  }
});

test("one walk measures, fills and compares the same bytes", () => {
  const text = new TextEncoder().encode(law.walk.text);
  const walk = (out: ByteSink): void => {
    out.byte(law.walk.byte);
    out.varint(text.length);
    out.bytes(text);
  };
  const lengths: number[] = [];
  const bytes = encodeSized(walk, (length) => lengths.push(length));
  expect(hex(bytes)).toBe(law.walk.hex);
  expect(lengths).toEqual([bytes.length]);
  expect(matchesEncoding(walk, bytes)).toBe(true);
  expect(matchesEncoding(walk, bytes.subarray(0, bytes.length - 1))).toBe(false);
  expect(matchesEncoding(walk, Uint8Array.from([...bytes, 0]))).toBe(false);
  for (let at = 0; at < bytes.length; at++) expect(matchesEncoding(walk, bytes.with(at, bytes[at]! ^ 1))).toBe(false);
});

test("a refused length allocates nothing", () => {
  expect(() => encodeSized((out) => out.byte(0), () => { throw new Error("byte limit"); })).toThrow("byte limit");
});
