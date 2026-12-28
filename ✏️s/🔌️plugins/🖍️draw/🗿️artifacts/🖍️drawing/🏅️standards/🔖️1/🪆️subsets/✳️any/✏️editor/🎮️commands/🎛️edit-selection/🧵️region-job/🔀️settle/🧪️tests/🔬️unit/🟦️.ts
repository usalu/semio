/** 🧪️ Settling again starts from the original mutations and gives the same result. */
import { expect, test } from "bun:test";
import fixture from "../../🧫️fixtures/🔣️.json";
import { settledOrder, type Mutation } from "../../🟦️.ts";

for (const row of fixture.cases) test("settle: " + row.name, () => {
  let current = [...fixture.layers];
  for (const round of row.rounds as { insert?: string; change?: string; refused?: boolean; order?: string[] }[]) {
    if (round.insert) current = [round.insert, ...current];
    if (round.refused) continue;
    expect(settledOrder(fixture.layers, current, fixture.mutations as Mutation[])).toEqual(round.order!);
  }
});
