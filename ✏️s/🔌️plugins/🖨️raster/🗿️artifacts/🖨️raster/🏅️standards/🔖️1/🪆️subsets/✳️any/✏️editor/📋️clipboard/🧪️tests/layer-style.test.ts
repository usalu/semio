/** 🧪️ Checks the shared clipboard layer records against the platform's JSON and UTF-8 readers. */
import { describe, expect, test } from "bun:test";
import fixture from "./🧫️fixtures/🎨️layer-style.json";

const text = (hex: string) => new TextDecoder("utf-8", { fatal: true }).decode(Buffer.from(hex, "hex"));

describe("📋️ copied layer style record", () => {
  for (const { width, height, layer, record } of fixture.cases) {
    test(`carries ${layer.name}`, () => {
      const parsed = JSON.parse(record);
      expect([parsed.width, parsed.height]).toEqual([width, height]);
      expect([text(parsed.name), parsed.opacity, parsed.blendMode]).toEqual([layer.name, layer.opacity, layer.blendMode]);
      expect(parsed.mask?.slice(0, 3).map(Boolean)).toEqual(layer.mask === null ? undefined : [layer.mask.enabled, layer.mask.linked, layer.mask.invert]);
      expect(parsed.maskKey === undefined ? undefined : text(parsed.maskKey)).toBe(layer.mask?.imageKey);
    });
  }
});
