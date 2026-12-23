/** 🧪️ A second naming of the shared cases, written only to check the Rust one, and the uniqueness the fixture promises. */

import { describe, expect, it } from "vitest";
import fixture from "../../🧫️fixtures/🔣️.json";

type Source = { readonly label: string | null; readonly word: string; readonly inputs: readonly number[] };

function counts(names: readonly string[]): ReadonlyMap<string, number> {
  return names.reduce((found, name) => found.set(name, (found.get(name) ?? 0) + 1), new Map<string, number>());
}

function distinctNames(sources: readonly Source[]): string[] {
  const bases = sources.map((source) => source.label ?? source.word);
  const shared = counts(bases);
  const qualified = sources.map((source, index) => {
    const wired = [...new Set(source.inputs.map((input) => bases[input]!))];
    return shared.get(bases[index]!)! > 1 && wired.length ? `${bases[index]} · ${wired.join(", ")}` : bases[index]!;
  });
  const repeated = counts(qualified);
  const taken = new Set(qualified.filter((name) => repeated.get(name) === 1));
  return qualified.map((name) => {
    if (repeated.get(name) === 1) return name;
    let ordinal = 1;
    while (taken.has(`${name} ${ordinal}`)) ordinal += 1;
    taken.add(`${name} ${ordinal}`);
    return `${name} ${ordinal}`;
  });
}

describe("flow node names", () => {
  for (const row of fixture.names) {
    it(row.name, () => {
      const names = distinctNames(row.nodes);
      expect(names).toEqual(row.expected);
      expect(new Set(names).size).toBe(names.length);
    });
  }
});
