import { describe, expect, it } from "vitest";
import fixture from "./shown-example.json";
import { readShownExampleV1, writeShownExampleV1 } from "../🟦️.ts";

describe("shown example", () => {
  it.each(fixture.cases)("$case", ({ written, offered, shown }) => {
    const held = new Map<string, string>();
    const storage = { get: (key: string) => held.get(key) ?? null, set: (key: string, value: string) => void held.set(key, value), remove: (key: string) => void held.delete(key) };
    for (const [app, exampleId] of written) writeShownExampleV1(storage, "plugin", app!, exampleId!);
    expect(readShownExampleV1(storage, "plugin", "app", offered.map((id) => ({ id })))).toBe(shown);
  });
});
