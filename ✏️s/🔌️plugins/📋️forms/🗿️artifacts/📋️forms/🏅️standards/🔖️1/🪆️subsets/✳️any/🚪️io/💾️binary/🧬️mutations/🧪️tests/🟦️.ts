/** 🧫️ The shared operation bytes are written and read identically by both implementations and by the framework's independent pack reader. */
import { expect, test } from "bun:test";
import { decodePackValue, isPackInteger } from "@semio-tech/framework/packs";
import fixture from "./🧫️fixtures/🔣️.json";
import { FORMS_OP_NAMES, decodeFormsOp, encodeFormsOp, type FormsOp } from "../🟦️.ts";
import { portableValue } from "./🧱️neutral/🟦️.ts";

const cases = fixture.cases.map(row => ({ bytes: new Uint8Array(Buffer.from(row.hex, "hex")), op: { mutation: row.mutation, payload: portableValue(row.payload) } as FormsOp }));
/** 🔍️ The framework reader's view of one neutral value: integers as decimal text. */
function plain(value: any): unknown {
  switch (value.kind) {
    case "null": return null;
    case "unsigned": case "signed": return BigInt(value.value).toString();
    case "float": return new DataView(new BigUint64Array([BigInt("0x" + value.bits)]).buffer).getFloat64(0, true);
    case "bytes": return new Uint8Array(value.octets);
    case "array": return value.items.map(plain);
    case "object": return Object.fromEntries(value.members.map((member: any) => [member.name, plain(member.value)]));
    default: return value.value;
  }
}
function read(value: any): unknown {
  if (isPackInteger(value)) return value.value.toString();
  if (value instanceof Uint8Array) return new Uint8Array(value);
  if (Array.isArray(value)) return value.map(read);
  return value !== null && typeof value === "object" ? Object.fromEntries(Object.entries(value).map(([key, entry]) => [key, read(entry)])) : value;
}

test("Forms operation bytes round-trip byte-exactly for every mutation", () => {
  expect(new Set(cases.map(row => row.op.mutation))).toEqual(new Set(FORMS_OP_NAMES));
  for (const { bytes, op } of cases) {
    expect(encodeFormsOp(op)).toEqual(bytes);
    expect(decodeFormsOp(bytes)).toEqual(op);
  }
});

test("Forms operation bytes are readable by the framework pack reader", () => {
  cases.forEach(({ bytes }, at) => {
    expect(bytes[0]).toBe(1);
    expect(bytes[1]).toBe(FORMS_OP_NAMES.indexOf(cases[at]!.op.mutation));
    expect(read(decodePackValue(bytes.subarray(2)))).toEqual(plain(fixture.cases[at]!.payload));
  });
});

test("Forms truncated or corrupt operation bytes are refused", () => {
  for (const { bytes } of cases) {
    for (let length = 0; length < bytes.length; length++) expect(() => decodeFormsOp(bytes.subarray(0, length))).toThrow();
    expect(() => decodeFormsOp(new Uint8Array([...bytes, 0]))).toThrow();
    expect(() => decodeFormsOp(new Uint8Array([2, ...bytes.subarray(1)]))).toThrow();
    expect(() => decodeFormsOp(new Uint8Array([1, FORMS_OP_NAMES.length, ...bytes.subarray(2)]))).toThrow();
    for (let at = 0; at < bytes.length; at += Math.max(1, Math.floor(bytes.length / 64))) {
      const corrupt = bytes.slice();
      corrupt[at] = corrupt[at]! ^ 0xff;
      try { expect(encodeFormsOp(decodeFormsOp(corrupt))).toEqual(corrupt); } catch (error) { expect(error).toBeInstanceOf(Error); }
    }
  }
});

test("Forms operations nested past the wire depth are refused", () => {
  let value: any = { kind: "null" };
  for (let level = 0; level < 70; level++) value = { kind: "array", items: [value] };
  expect(() => encodeFormsOp({ mutation: "deleteStep", payload: { kind: "object", members: [{ name: "id", value }] } })).toThrow();
});
