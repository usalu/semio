/** 🔮️ The third-party oracle of the class legend fixture: d3-array groups the coloured features and reproduces the rows the
 * Rust policy derives. */
import { ascending, extent, group, rollups, sort } from "d3-array";
import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🗂️class-legend/🔣️.json";

type Data = Record<string, unknown>;
type Row = { color: string; min?: number; max?: number; values?: unknown[] };

const unclassed = new Set(["id", "label", "name", "lon", "lat", "points", "ring", "color", "stroke_width", "opacity"]);
const scalar = (raw: unknown): boolean => (typeof raw === "string" && raw !== "") || typeof raw === "boolean" || Number.isFinite(raw);
const numberOf = (raw: unknown): number | undefined => {
  const text = String(raw).trim();
  return typeof raw === "boolean" || /^[-+]?0\d/.test(text) || text === "" || !Number.isFinite(Number(text)) ? undefined : Number(text);
};
const order = (left: unknown, right: unknown): number =>
  ascending(numberOf(left) ?? Number.POSITIVE_INFINITY, numberOf(right) ?? Number.POSITIVE_INFINITY) || ascending(String(left).toLowerCase(), String(right).toLowerCase()) || ascending(String(left), String(right));

const legend = (features: Data[]): { attribute: string; rows: Row[] } | null => {
  const coloured = features.filter((feature) => /^#[0-9a-f]{6}$/i.test(String(feature.color))).map((feature) => ({ ...feature, color: String(feature.color).toLowerCase() }) as Data);
  const colours = new Set(coloured.map((feature) => feature.color));
  if (colours.size < 2 || colours.size > 12) return null;
  const names = rollups(features.flatMap((feature) => Object.entries(feature).filter(([key, raw]) => !unclassed.has(key) && scalar(raw)).map(([key]) => key)), (held) => held.length, (key) => key);
  for (const [attribute] of sort(names, (left, right) => right[1] - left[1] || ascending(left[0], right[0]))) {
    const held = coloured.filter((feature) => scalar(feature[attribute]));
    const byColour = group(held, (feature) => String(feature.color));
    if (byColour.size < 2) continue;
    if (held.every((feature) => numberOf(feature[attribute]) !== undefined)) {
      const ranges = sort([...byColour].map(([color, members]) => { const [min, max] = extent(members, (feature) => numberOf(feature[attribute])!) as [number, number]; return { color, min, max }; }), (range) => range.min);
      if (ranges.every((range, index) => index === 0 || range.min > ranges[index - 1]!.max)) return { attribute, rows: ranges };
    }
    const values = group(held, (feature) => String(feature[attribute]));
    if (values.size > 12 || [...values.values()].some((members) => new Set(members.map((feature) => feature.color)).size > 1)) continue;
    const ordered = sort([...values.values()].map((members) => ({ color: String(members[0]!.color), value: members[0]![attribute] })), (left, right) => order(left.value, right.value));
    return { attribute, rows: [...group(ordered, (entry) => entry.color)].map(([color, entries]) => ({ color, values: entries.map((entry) => entry.value) })) };
  }
  return null;
};

describe("class legend fixture against d3", () => {
  it("derives the same legends", () => {
    for (const entry of fixture.cases) expect(legend([...entry.positions, ...entry.routes, ...entry.regions] as Data[]), entry.name).toEqual(entry.legend);
  });
});
