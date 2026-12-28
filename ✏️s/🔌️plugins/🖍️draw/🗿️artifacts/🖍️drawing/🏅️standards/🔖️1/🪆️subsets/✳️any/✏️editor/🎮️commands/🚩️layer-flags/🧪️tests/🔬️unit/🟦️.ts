/** 🔬️ The shared layer flag cases; fast-json-patch independently applies the planned changes to the same layers. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import { applyPatch } from "fast-json-patch";
import { toggleLayerFlag, type FlagLayer, type LayerFlag } from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };

const validate = new Ajv({ strict: false }).compile(schema);

const paths = (layers: readonly FlagLayer[], base = ""): [string, string, FlagLayer][] => layers.flatMap((layer, index) => [[layer.id, `${base}/${index}`, layer], ...paths(layer.children ?? [], `${base}/${index}/children`)] as [string, string, FlagLayer][]);

for (const row of fixture.cases) test(row.name, () => {
  const flag = row.flag as LayerFlag, layers = fixture.layers as FlagLayer[];
  expect(validate({ ids: row.ids })).toBe(true);
  const changes = toggleLayerFlag(layers, row.ids, flag);
  expect(changes).toEqual(row.changes as never);
  const rows = paths(layers), path = new Map(rows.map(([id, at]) => [id, at]));
  const after = applyPatch(structuredClone(layers), changes.map((change) => ({ op: "replace" as const, path: `${path.get(change.layerId)}/${flag}`, value: change.value })), true, false).newDocument;
  const first = rows.find(([id]) => row.ids.includes(id) && id === row.ids.find((named) => path.has(named)))?.[2];
  if (first) for (const [id, , layer] of paths(after)) if (row.ids.includes(id)) expect(layer[flag]).toBe(!first[flag]);
});
