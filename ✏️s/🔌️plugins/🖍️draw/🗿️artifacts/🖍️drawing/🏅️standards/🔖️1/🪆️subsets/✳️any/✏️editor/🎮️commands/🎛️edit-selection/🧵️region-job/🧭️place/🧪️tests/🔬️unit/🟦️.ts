/** 🧪️ Placement and its checks against the shared cases, whose positions are worked out by hand; no library covers them. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔣️.json";
import { check, place, type PlaceLayer, type Planned } from "../../🟦️.ts";

type Edit = { set?: string; move?: string; to?: number; into?: string } & Partial<PlaceLayer>;

function apply(layers: PlaceLayer[], edit: Edit): PlaceLayer[] {
  const { set, move, to, into, ...values } = edit;
  if (set !== undefined) return layers.map((layer) => (layer.id === set ? { ...layer, ...values } : layer.children ? { ...layer, children: apply(layer.children, edit) } : layer));
  const moved = layers.find((layer) => layer.id === move)!;
  const rest = layers.filter((layer) => layer !== moved);
  if (into !== undefined) return rest.map((layer) => (layer.id === into ? { ...layer, children: [...(layer.children ?? []), moved] } : layer));
  return [...rest.slice(0, to), moved, ...rest.slice(to)];
}

describe("region result placement", () => {
  for (const row of fixture.cases) test(row.name, () => {
    for (const round of row.rounds) {
      const layers = (round.edits as Edit[]).reduce(apply, fixture.layers as unknown as PlaceLayer[]);
      const planned = row.planned as unknown as Planned;
      expect(check(layers, planned)).toBe(round.refused);
      if (round.refused === null) expect(place(layers, planned).created).toEqual(round.placed);
    }
  });
});
