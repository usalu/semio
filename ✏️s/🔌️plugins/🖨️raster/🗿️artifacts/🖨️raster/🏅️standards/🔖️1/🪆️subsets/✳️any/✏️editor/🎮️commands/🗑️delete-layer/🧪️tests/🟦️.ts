//! 🧪️ The released images of every row, derived again with lodash from the fixture's layers.
import { expect, test } from "bun:test";
import _ from "lodash";
import fixture from "./🧫️fixtures/🔣️.json";

type Layer = { id: string; imageKey?: string; mask?: { imageKey?: string }; children?: Layer[] };

const without = (layers: Layer[], ids: string[]): Layer[] => _.reject(layers, (layer) => ids.includes(layer.id)).map((layer) => (layer.children ? { ...layer, children: without(layer.children, ids) } : layer));
const flat = (layers: Layer[]): Layer[] => _.flatMap(layers, (layer) => [layer, ...flat(layer.children ?? [])]);
const keys = (layers: Layer[]): string[] => _.uniq(_.compact(_.flatMap(flat(layers), (layer) => [layer.imageKey, layer.mask?.imageKey])));

test("deleting a layer releases exactly the images nothing else shows", () => {
  for (const row of fixture.cases) {
    const layers = without(fixture.layers as unknown as Layer[], row.without ?? []);
    const removed = flat(layers).filter((layer) => layer.id === row.layerId);
    expect(_.sortBy(_.difference(keys(removed), keys(without(layers, [row.layerId])))), row.name).toEqual(_.sortBy(row.released));
  }
});
