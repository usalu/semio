import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { document, ID } from "../../../../../../../✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🚪️two-room-corridor/🟦️.ts";
import { applyWfc2dMutation } from "../../../../../../../✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🟦️.ts";
import contract from "./wfc-2d-headless-cases.json";

assert.equal(ID, contract.example);
const encoded = new DataView(new ArrayBuffer(8));
const weight = ({ bits }: {bits: bigint}) => {
  encoded.setBigUint64(0, bits);
  return encoded.getFloat64(0);
};
using sqlite = new Database(":memory:");
const exhaustive = sqlite.query<{ tiles: string }, {
  $slots: string; $tiles: string; $edges: string; $rules: string;
}>(`
  WITH RECURSIVE assignments(depth, tiles) AS (
    SELECT 0, json('{}')
    UNION ALL
    SELECT depth + 1, json_set(tiles, '$."' || (slot.value ->> 'id') || '"', tile.value ->> 'id')
    FROM assignments, json_each($slots) AS slot, json_each($tiles) AS tile
    WHERE slot.key = depth
      AND ((slot.value ->> 'pin') IS NULL OR (slot.value ->> 'pin') = (tile.value ->> 'id'))
  )
  SELECT tiles FROM assignments
  WHERE depth = json_array_length($slots) AND NOT EXISTS (
    SELECT 1 FROM json_each($edges) AS edge
    WHERE EXISTS (
      SELECT 1 FROM json_each($rules) AS rule
      WHERE (rule.value ->> 'relation' IS NULL OR (rule.value ->> 'relation') = (edge.value ->> 'relation'))
        AND (rule.value ->> 'allowed') = 0
        AND (
          ((rule.value ->> 'a') = json_extract(tiles, '$."' || (edge.value ->> 'from') || '"')
            AND (rule.value ->> 'b') = json_extract(tiles, '$."' || (edge.value ->> 'to') || '"'))
          OR ((rule.value ->> 'b') = json_extract(tiles, '$."' || (edge.value ->> 'from') || '"')
            AND (rule.value ->> 'a') = json_extract(tiles, '$."' || (edge.value ->> 'to') || '"'))
        )
    ) OR NOT EXISTS (
      SELECT 1 FROM json_each($rules) AS rule
      WHERE (rule.value ->> 'relation' IS NULL OR (rule.value ->> 'relation') = (edge.value ->> 'relation'))
        AND (rule.value ->> 'allowed') = 1
        AND (
          ((rule.value ->> 'a') = json_extract(tiles, '$."' || (edge.value ->> 'from') || '"')
            AND (rule.value ->> 'b') = json_extract(tiles, '$."' || (edge.value ->> 'to') || '"'))
          OR ((rule.value ->> 'b') = json_extract(tiles, '$."' || (edge.value ->> 'from') || '"')
            AND (rule.value ->> 'a') = json_extract(tiles, '$."' || (edge.value ->> 'to') || '"'))
        )
    )
  )
  ORDER BY tiles
`);

const cases = contract.cases.map(test => {
  const snapshot = test.pins.reduce((current, pin) => applyWfc2dMutation({ PinSlot: pin }, current), document());
  const slots = snapshot.slots.map(({ id, pinnedTileId }) => ({ id, pin: pinnedTileId ?? null }));
  const edges = snapshot.edges.map(({ fromSlotId, toSlotId, relation }) => ({ from: fromSlotId, to: toSlotId, relation }));
  const tiles = snapshot.tiles.map(tile => ({ id: tile.id, weight: weight(tile.weight) }));
  const rules = snapshot.rules.map(rule => ({ a: rule.tileAId, b: rule.tileBId, relation: rule.relation ?? null, allowed: rule.allowed }));
  const assignments = exhaustive.all({
    $slots: JSON.stringify(slots),
    $edges: JSON.stringify(edges),
    $tiles: JSON.stringify(tiles),
    $rules: JSON.stringify(rules),
  }).map(row => JSON.parse(row.tiles));
  assert.equal(assignments.length, test.solutions, test.id);
  console.log(test.id, assignments.length);
  return { id: test.id, seed: Number(snapshot.seed), slots, edges, tiles, rules, assignments };
});
await Bun.write(new URL("./🗑️generated/wfc-2d-headless-input.json", import.meta.url), JSON.stringify(cases, null, 2));
