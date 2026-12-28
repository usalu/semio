/** 🚧️ The drawing limits over generated documents and histories, counted a second time by d3-hierarchy. */
import { describe, expect, test } from "bun:test";
import { hierarchy } from "d3-hierarchy";
import { DRAWING_EDITABLE_ITEMS, DRAWING_SHOWN_ASSETS, DRAWING_SHOWN_LAYERS, DRAWING_SHOWN_SEGMENTS, drawingExcess, drawingSize, type DrawingSizedLayer } from "../../🟦️.ts";
import spec from "../../🧫️fixtures/🔣️.json";

type Row = (typeof spec.cases)[number];
type Layer = { id: string; kind: string; children?: Layer[]; segments?: number[] };

const leaves = (count: number, name: string): Layer[] => Array.from({ length: count }, (_, at) => ({ id: `${name}${at}`, kind: "path", segments: [] }));
const generate = ({ roots, groups, children, segments }: Row["document"]): Layer[] => {
  const layers = [...leaves(roots, "r"), ...Array.from({ length: groups }, (_, group) => ({ id: `g${group}`, kind: "group", children: leaves(children, `g${group}c`) }))];
  if (segments > 0) layers[0] = { ...layers[0]!, segments: Array.from({ length: segments }, (_, at) => at) };
  return layers;
};
const nodes = (layers: Layer[]) => hierarchy<Layer>({ id: "", kind: "root", children: layers }, (node) => node.children).descendants().slice(1);
const size = (layers: Layer[], assets: number) => drawingSize(layers as DrawingSizedLayer[], assets);

function edited(row: Row): { layers: Layer[]; assets: number } {
  const layers = generate(row.document).slice(row.edit.remove);
  if (row.edit.nest > 0) {
    const at = layers.findIndex((layer) => layer.kind === "group");
    layers[at] = { ...layers[at]!, children: [...layers[at]!.children!, ...leaves(row.edit.nest, "m")] };
  }
  if (row.edit.segments > 0) layers[0] = { ...layers[0]!, segments: [...layers[0]!.segments!, ...Array.from({ length: row.edit.segments }, (_, at) => at)] };
  return { layers: [...layers, ...leaves(row.edit.insert, "n")], assets: row.document.assets + row.edit.assets };
}

type Operation = { create: string } | { remove: string };
const replay = (base: Layer[], history: readonly Operation[]): Layer[] =>
  history.reduce((layers, operation) => ("create" in operation ? [...layers, { id: operation.create, kind: "path", segments: [] }] : layers.filter((layer) => layer.id !== operation.remove)), base);
const admitted = (before: Layer[], after: Layer[]) => drawingExcess(size(before, 0), size(after, 0));

describe("drawing limits", () => {
  test("shares the fixture's limits", () => {
    expect([DRAWING_SHOWN_LAYERS, DRAWING_SHOWN_ASSETS, DRAWING_SHOWN_SEGMENTS, DRAWING_EDITABLE_ITEMS]).toEqual([spec.limits.shownLayers, spec.limits.shownAssets, spec.limits.shownSegments, spec.limits.editableItems]);
  });

  for (const row of spec.cases) {
    test(row.name, () => {
      const layers = generate(row.document);
      const before = size(layers, row.document.assets);
      const next = edited(row);
      const after = size(next.layers, next.assets);
      expect([before.layers, after.layers]).toEqual([nodes(layers).length, nodes(next.layers).length]);
      expect(drawingExcess(before, after)).toEqual(row.refusal as ReturnType<typeof drawingExcess>);
    });
  }

  test("two copies that pass a limit together replay to one drawing that only shrinks", () => {
    const { history } = spec;
    const base = leaves(history.base, "r");
    const [first, second] = history.copies.map((count, copy) => Array.from({ length: count }, (_, at): Operation => ({ create: `c${copy}-${at}` })));
    expect([admitted(base, replay(base, first!)), admitted(base, replay(base, second!))]).toEqual([null, null]);
    const [one, other] = [replay(base, [...first!, ...second!]), replay(replay(base, first!), second!)];
    expect(one).toEqual(other);
    expect(nodes(one).length).toBe(history.layers);
    expect(JSON.parse(JSON.stringify(one))).toEqual(one);
    expect(admitted(one, replay(one, [{ create: "late" }]))).toMatchObject({ count: history.refused.count });
    const shrunk = replay(one, Array.from({ length: history.removed }, (_, at): Operation => ({ remove: `r${at}` })));
    expect([admitted(one, shrunk), nodes(shrunk).length]).toEqual([null, history.shrunk]);
  });
});
