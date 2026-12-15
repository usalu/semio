import { expect, test } from "bun:test";
import Ajv from "ajv/dist/2020.js";
import law from "./🧫️fixtures/🚧️fold-decline/🔣️.json";
import schema from "./🧫️fixtures/🚧️fold-decline/🔣️.schema.json";

test("a funded fold quote that its scope keeps declining is refused after the limit, by an independent oracle", () => {
  expect(new Ajv({ strict: true }).validate(schema, law)).toBe(true);
  for (const row of law.cases) {
    let declined = 0;
    let refusedAt: number | null = null;
    row.turns.forEach((admitted, turn) => {
      declined = admitted ? 0 : declined + 1;
      if (refusedAt === null && declined >= law.limit) refusedAt = turn;
    });
    expect(refusedAt, row.name).toBe(row.refusedAt);
  }
});
