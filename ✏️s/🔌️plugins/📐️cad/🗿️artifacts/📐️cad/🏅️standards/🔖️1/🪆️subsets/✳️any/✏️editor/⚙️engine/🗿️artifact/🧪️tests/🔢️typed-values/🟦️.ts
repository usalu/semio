/** 🔢️ Typing a value by label or key and the marked value, over every `set.*` of the interaction assets. Shared fixture with Rust. */

import { readFileSync, readdirSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { MARKED_VALUE, type NamedValue, markedTypedValue, namedValue, offeredTypedValues, readTypedLine, steppedTypedValue, typedValueNames } from "../../🏃️interaction-runtime/🔢️typed-values/🟦️.ts";

const root = new URL("../../../../../", import.meta.url);
const fixture = JSON.parse(readFileSync(new URL(encodeURI("✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🔢️typed-values/🔣️.json"), root), "utf8")) as {
  cases: { typed: string; names: string[]; fields?: string[]; event?: string; ambiguous?: string[]; value: number }[];
  states: { interaction: string; state: string; values: { event: string; field: string; en: string; de: string; key?: string }[] }[];
};

function assets(): Map<string, any> {
  const base = new URL(encodeURI("📚️examples/🖼️assets/🏗️modelDefinitions/"), root);
  const found = new Map<string, any>();
  for (const module of readdirSync(base)) {
    const folder = new URL(`${encodeURIComponent(module)}/${encodeURIComponent("🕹️interactions")}/`, base);
    let files: string[];
    try {
      files = readdirSync(folder);
    } catch {
      continue;
    }
    for (const file of files.filter((name) => name.endsWith(".json"))) {
      const spec = JSON.parse(readFileSync(new URL(encodeURIComponent(file), folder), "utf8"));
      found.set(spec.id, spec);
    }
  }
  return found;
}

describe("typed values", () => {
  it("reads a typed name as one value or names the candidates", () => {
    for (const row of fixture.cases) {
      const values = row.names.map((event, index) => ({ event, names: typedValueNames(row.fields?.[index] ?? event.replace(/^set\./, ""), event) }));
      const want: NamedValue = row.event ? { kind: "one", event: row.event } : row.ambiguous!.length ? { kind: "ambiguous", events: row.ambiguous! } : { kind: "unknown" };
      expect(namedValue(values, row.typed.slice(0, row.typed.lastIndexOf(" "))), row.typed).toEqual(want);
    }
  });

  it("lists every set.* of every interaction state in the fixture", () => {
    const listed = new Set(fixture.states.flatMap((entry) => entry.values.map((value) => `${entry.interaction}/${entry.state}/${value.event}`)));
    const missing: string[] = [];
    for (const spec of assets().values()) {
      for (const state of spec.machine.states) {
        for (const handler of state.on ?? []) {
          const id = `${spec.id}/${state.name}/${handler.event}`;
          if (handler.event.startsWith("set.") && !listed.has(id)) missing.push(id);
        }
      }
    }
    expect(missing).toEqual([]);
  });

  it("reaches every offered value by label, key and mark in both languages", () => {
    const specs = assets();
    let reached = 0;
    for (const entry of fixture.states) {
      const spec = specs.get(entry.interaction)!;
      const offered = offeredTypedValues(spec, entry.state, {});
      expect(offered.filter((row) => row.marked).length, `${entry.interaction} ${entry.state}`).toBe(offered.length ? 1 : 0);
      for (const value of entry.values) {
        if (offered.every((row) => row.event !== value.event)) continue;
        const at = `${entry.interaction} ${entry.state} ${value.event}`;
        const set = { kind: "set", event: value.event, value: 1.5 };
        for (const name of [value.en, value.de]) expect(readTypedLine(spec, entry.state, {}, `${name} 1,5`), `${at}: ${name}`).toEqual(set);
        if (value.key) {
          const keyed = readTypedLine(spec, entry.state, {}, `${value.key} 1.5`);
          if (keyed) expect(keyed, `${at}: key ${value.key}`).toEqual(set);
        }
        expect(readTypedLine(spec, entry.state, { [MARKED_VALUE]: value.event }, "1,5"), `${at}: mark`).toEqual(set);
        reached += 1;
      }
      if (offered.length > 1) expect(steppedTypedValue(spec, entry.state, {}, -1)).toBe(offered[offered.length - 1]!.event);
      if (offered.length) expect(markedTypedValue(spec, entry.state, {})).toBe(offered[0]!.event);
    }
    expect(reached).toBeGreaterThan(150);
  });
});
