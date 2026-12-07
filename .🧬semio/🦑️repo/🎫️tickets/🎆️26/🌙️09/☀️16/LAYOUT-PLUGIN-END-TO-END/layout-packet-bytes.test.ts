import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

const fixture = JSON.parse(readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️clipboard/📦️packet-bytes/🧪️tests/layout-packet-bytes.fixture.json", import.meta.url), "utf8"));

test("streamed packet bytes preserve characters split across fragments", () => {
  const bytes = Buffer.from(fixture.text);
  const decoder = new TextDecoder("utf-8", { fatal: true });
  let text = "";
  for (let at = 0; at < bytes.length; at += fixture.fragmentBytes) {
    text += decoder.decode(bytes.subarray(at, at + fixture.fragmentBytes), { stream: true });
  }
  text += decoder.decode();
  expect(text).toBe(fixture.text);
  expect(JSON.parse(text).text).toBe("Aε🚀漢\nB");
});

test("incomplete, surrogate, out-of-range and overlong fragments are invalid", () => {
  for (const sequence of fixture.invalid) {
    const decoder = new TextDecoder("utf-8", { fatal: true });
    expect(() => {
      for (const byte of sequence) decoder.decode(Uint8Array.of(byte), { stream: true });
      decoder.decode();
    }).toThrow();
  }
});
