/** 🔮️ Reference rules for selection-to-preview and item order, held against the cases the Rust preview is held to. */
import { describe, expect, it } from "bun:test";
import { includes } from "lodash";
import fixture from "../../🧫️fixtures/🖼️selection/🔣️.json";

type Value = null | boolean | number | string | Value[] | { [key: string]: Value };
type Kind = "drawing" | "handle" | "point" | "vector" | "plane" | "mesh";
type Leaf = { readonly kind: Kind; readonly handle?: string } | "invalid";

const record = (value: Value | undefined): { [key: string]: Value } | undefined => (value !== null && typeof value === "object" && !Array.isArray(value) ? value : undefined);
const byName = (left: string, right: string): number => Buffer.compare(Buffer.from(left), Buffer.from(right));
const geometryHandle = (handle: string): boolean => /^(solid|shell|face|wire|edge|vertex|compound|curve|surface)-/.test(handle) || /^[0-9a-fA-F]{64}$/.test(handle);
const finite = (value: Value | undefined): boolean => ["x", "y", "z"].every((axis) => Number.isFinite(record(value)?.[axis]));

/** 📐️ The typed leaf a value is, before its fields are entered. */
function leaf(value: { [key: string]: Value }): Leaf | undefined {
  const handle = value.handle;
  switch (value.$schema) {
    case "draw.drawing":
      return typeof handle === "string" ? { kind: "drawing", handle } : undefined;
    case "geometry":
    case "vertex":
    case "edge":
    case "face":
    case "shell":
      return typeof handle === "string" && geometryHandle(handle) ? { kind: "handle", handle } : undefined;
    case "point":
    case "vector":
      return finite(value) ? { kind: value.$schema } : undefined;
    case "plane":
      return finite(value.origin) && finite(value.normal) ? { kind: "plane" } : "invalid";
    case "mesh":
      return typeof value.preview === "string" && typeof value.data === "string" ? { kind: "mesh" } : "invalid";
    default:
      return undefined;
  }
}

/** 🕳️ Every leaf under one channel value, lists by index, records by name. */
function walk(value: Value, found: Exclude<Leaf, "invalid">[]): void {
  if (Array.isArray(value)) {
    for (const entry of value) walk(entry, found);
    return;
  }
  const map = record(value);
  if (!map) return;
  const typed = leaf(map);
  if (typed) {
    if (typed !== "invalid") found.push(typed);
    return;
  }
  const names = Object.keys(map);
  const ordered = map.$schema === "list" ? names.filter((name) => /^(0|[1-9][0-9]*)$/.test(name)).sort((left, right) => Number(left) - Number(right)) : names.sort(byName);
  for (const name of ordered) walk(map[name]!, found);
}

/** 🖼️ The preview of one case: the shown items and the surface they need. */
function preview(widgets: readonly string[], previewOff: readonly string[], selected: readonly string[], evaluation: { [key: string]: Value }): { mode: string; items: string[] } {
  const chosen = widgets.filter((widget) => includes(selected, widget));
  const shown = chosen.length ? chosen : widgets.filter((widget) => !includes(previewOff, widget));
  const items: string[] = [];
  const kinds = new Set<Kind>();
  const seen = new Set<string>();
  for (const widget of shown) {
    const node = record(evaluation[widget]);
    const out = record(node?.out);
    const channels = out && Object.keys(out).length ? out : record(node?.in);
    for (const channel of Object.keys(channels ?? {}).sort(byName)) {
      const found: Exclude<Leaf, "invalid">[] = [];
      walk(channels![channel]!, found);
      found.forEach((item, index) => {
        if (item.handle !== undefined) {
          if (seen.has(item.handle)) return;
          seen.add(item.handle);
        }
        kinds.add(item.kind);
        items.push(`${widget}@${channel}#${index}:${item.kind}`);
      });
    }
  }
  const mode = [...kinds].some((kind) => kind !== "drawing") ? "geometry" : kinds.size ? "drawing" : "empty";
  return { mode, items };
}

describe("flow preview selection", () => {
  for (const test of fixture.cases) {
    it(test.name, () => {
      expect(preview(test.widgets, test.previewOff, test.selected, test.eval as { [key: string]: Value })).toEqual(test.expected);
    });
  }
});
