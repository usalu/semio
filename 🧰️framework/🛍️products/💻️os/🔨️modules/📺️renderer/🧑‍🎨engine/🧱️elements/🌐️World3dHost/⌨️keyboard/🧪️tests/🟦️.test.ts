import { describe, expect, it } from "vitest";
import fixture from "./🔣️.json";
import { editorBindsKeyV1 } from "../🟦️.ts";

describe("keys a focused 3D view leaves to the editor", () => {
  it.each(fixture.cases)("$case", ({ key, shift, alt, overrides, bound }: { key: string; shift?: boolean; alt?: boolean; overrides: Record<string, string>; bound: boolean }) => {
    const event = { key, ctrlKey: false, metaKey: false, shiftKey: shift === true, altKey: alt === true };
    expect(editorBindsKeyV1(event, fixture.bindings, new Map(Object.entries(overrides)))).toBe(bound);
  });
});
