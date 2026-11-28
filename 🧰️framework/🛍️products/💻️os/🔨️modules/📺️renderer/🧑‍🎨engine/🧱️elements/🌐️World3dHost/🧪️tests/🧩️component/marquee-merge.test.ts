import { describe, expect, test } from "bun:test";
import { difference, union, xor } from "lodash";
import fixture from "../🧫️fixtures/🎯️marquee-merge.json";
import { mergeMarqueeInstanceIds } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import type { MergeMode } from "@semio-tech/framework";

const targetOf = (id: string) => fixture.instances.find((instance) => instance.id === id)?.interactionId ?? id;
const oracle = (mode: MergeMode, current: string[], hits: string[]): string[] => {
  const incoming = [...new Set(hits.map(targetOf))];
  const merged = mode === "additive" ? union(current, incoming) : mode === "subtractive" ? difference(current, incoming) : mode === "invertive" ? xor(current, incoming) : incoming;
  const rendered = new Set(fixture.instances.map((instance) => targetOf(instance.id)));
  return [...fixture.instances.filter((instance) => merged.includes(targetOf(instance.id))).map((instance) => instance.id), ...merged.filter((id) => !rendered.has(id))];
};

describe("marquee merge on interaction targets", () => {
  for (const { name, mode, current, hits, expected } of fixture.cases) {
    test(name, () => {
      expect(mergeMarqueeInstanceIds(mode as MergeMode, fixture.instances, current, hits)).toEqual(expected);
      expect(oracle(mode as MergeMode, current, hits)).toEqual(expected);
    });
  }
});
