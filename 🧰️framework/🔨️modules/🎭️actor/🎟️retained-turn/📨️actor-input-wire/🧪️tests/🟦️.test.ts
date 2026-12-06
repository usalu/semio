import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { decodePackValue, encodePackValue, packUInt } from "../../../../🎁️packs/🟦️.ts";
import { createActorInputWireV1 } from "../🟦️.ts";
import fixture from "./🔣️.json";

const wire = createActorInputWireV1();
const root = resolve(import.meta.dir, "../../../../../..");

test("instance-open preserves ArrayBuffer asset bytes as compact Pack bytes", () => {
  const db = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const source = new Uint8Array(row.bytes).buffer;
      const event = wire.event({ tag: "instance-open", val: { assets: [[row.name, source]] } }) as { val: { assets: [string, Uint8Array][] } };
      const value = event.val.assets[0]![1];
      const expected = (db.query("select value from json_each(?) order by cast(key as integer)").all(JSON.stringify(row.bytes)) as { value: number }[]).map(row => row.value);
      expect(value).toBeInstanceOf(Uint8Array);
      expect([...value]).toEqual(expected);
      expect(decodePackValue(wire.encode(event))).toEqual(event);
      expect(wire.encode(event)).toEqual(encodePackValue(event));
      const array = { bytes: row.bytes };
      expect(decodePackValue(wire.encode(array))).toEqual({ bytes: row.bytes.map(value => packUInt(BigInt(value))) });
    }
  } finally { db.close(); }
});

test("the complete font catalog round-trips without a scalar per byte", () => {
  const catalog = JSON.parse(readFileSync(resolve(root, "🧰️framework/🔨️modules/🖱️ui/🖌️render/🧪️tests/🧫️fixtures/🔤️text-fonts/🔣️.json"), "utf8")) as { fonts: { assetPath: string; byteLength: number }[] };
  const assets = catalog.fonts.map(font => {
    const bytes = readFileSync(resolve(root, "🧰️framework/🔨️modules/🖼️assets/🔤️fonts", font.assetPath));
    expect(bytes.byteLength).toBe(font.byteLength);
    return [font.assetPath, new Uint8Array(bytes).buffer] as const;
  });
  const total = assets.reduce((sum, [, bytes]) => sum + bytes.byteLength, 0);
  expect(total).toBeGreaterThan(1 << 20);
  const event = wire.event({ tag: "instance-open", val: { assets } }) as { val: { assets: [string, Uint8Array][] } };
  const encoded = wire.encode(event);
  expect(encoded.length).toBeLessThan(total + 16_384);
  expect(decodePackValue(encoded)).toEqual(event);
});
