import { describe, expect, it } from "vitest";
import fixture from "./🔣️.json";
import { effectiveActionArgs, presentActionArgs } from "../../🟦️.ts";
import type { ActionArgDef } from "@semio-tech/framework-manifest/action-types-and-semantics";

describe("present values of a command form", () => {
  it.each(fixture.cases)("$case", ({ sources, chosen, values }) => {
    expect(presentActionArgs(sources as Record<string, string>, fixture.document, chosen)).toEqual(values);
  });

  it("seeds the form, leaves a typed value alone and keeps the declared default where nothing resolves", () => {
    const defs = [{ id: "width", schema: { kind: "number" }, default: 16 }, { id: "height", schema: { kind: "number" }, default: 16 }, { id: "depth", schema: { kind: "number" }, default: 1 }] as unknown as ActionArgDef[];
    const seed = presentActionArgs({ width: "/output/width", height: "/output/height", depth: "/output/depth" }, fixture.document, {});
    expect(effectiveActionArgs(defs, { height: 5 }, seed)).toEqual({ width: 32, height: 5, depth: 1 });
  });
});
