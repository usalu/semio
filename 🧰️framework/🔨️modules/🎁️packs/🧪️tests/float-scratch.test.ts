import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { encodePackValue, packInt, viewContextWireValue } from "../🟦️.ts";
import { writeF64 } from "../../📡️replication/🚪️io/💾️binary/🟦️.ts";
import fixture from "./float-scratch.json" with { type: "json" };
import carriers from "../../🛂️manifest/🪟️view-context/🧪️tests/🧫️fixtures/🔢️integer-carriers/🔣️.json" with { type: "json" };

const values = [0, -0, 1, -1.5, Number.MIN_VALUE, Number.MAX_VALUE, Infinity, -Infinity, NaN];

test("float writing respects independent caller scratch views and the two-argument API", () => {
  const db = new Database(":memory:");
  try {
    const first = new Uint8Array(24).fill(0xa5), second = new Uint8Array(24).fill(0x5a);
    const a = new DataView(first.buffer, 5, 8), b = new DataView(second.buffer, 9, 8);
    for (const [index, row] of fixture.cases.entries()) {
      const output: number[] = [], plain: number[] = [], expected = Buffer.alloc(8);
      expected.writeDoubleLE(values[index]!);
      writeF64(output, values[index]!, a); writeF64(plain, values[index]!);
      expect(Buffer.from(output).toString("hex")).toBe(row.littleEndian);
      expect(plain).toEqual(output);
      expect(db.query("SELECT hex(?1)=hex(?2) AS same").get(Buffer.from(output), expected)).toEqual({ same: 1 });
      expect(Buffer.from(first.slice(5, 13))).toEqual(expected);
      expect([...first.slice(0, 5), ...first.slice(13)]).toEqual(Array(16).fill(0xa5));
      writeF64([], -1.5, b);
      expect(Buffer.from(first.slice(5, 13))).toEqual(expected);
      expect([...second.slice(0, 9), ...second.slice(17)]).toEqual(Array(16).fill(0x5a));
    }
  } finally { db.close(); }
});

test("nested scene floats and typed blobs preserve the established Pack bytes", () => {
  const scene = { nodes: [{ id: "雪𝄞", label: "a\u0000b", bytes: new Uint8Array([0, 1, 128, 255]), nested: { value: null } }], edges: [], viewport: { x: 0, y: 0, zoom: 1 } };
  const a = encodePackValue(scene), b = encodePackValue(scene);
  expect(a).toEqual(b); expect(a.buffer).not.toBe(b.buffer);
  expect(createHash("sha256").update(a).digest("hex")).toBe(fixture.nestedSceneSha256);
});


test("existing integer-carrier and signed Pack fixtures remain byte exact", () => {
  const db = new Database(":memory:");
  try {
    for (const row of fixture.signed) {
      const bytes = encodePackValue(packInt(BigInt(row.value)));
      expect(Buffer.from(bytes).toString("hex")).toBe(row.packHex);
      expect(db.query("SELECT hex(?1)=upper(?2) AS same").get(bytes, row.packHex)).toEqual({ same: 1 });
    }
    const bytes = encodePackValue(viewContextWireValue(carriers.viewContext));
    expect(Buffer.from(bytes).toString("hex")).toBe(carriers.packHex);
    expect(db.query("SELECT hex(?1)=upper(?2) AS same").get(bytes, carriers.packHex)).toEqual({ same: 1 });
  } finally { db.close(); }
});
