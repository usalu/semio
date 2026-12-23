/** 🧮️ Law: every draw operator of the extension's catalogue has a table entry, one matrix row that adds it by its row key and then verifies it, and no table entry is stale. */
import { describe, expect, test } from "bun:test";
import words from "../../../../../../../../✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/🌐️translations/🔣️.json" with { type: "json" };
import matrix from "../../🧮️matrix/🔣️.json" with { type: "json" };
import table from "./🧫️fixtures/🔣️.json" with { type: "json" };

describe("generation2d operator journeys", () => {
  test("the table names exactly the draw operators", () => {
    expect(Object.keys(table).sort()).toEqual(Object.keys(words).sort());
  });
  for (const operator of Object.keys(words)) test(`${operator} is added and verified`, () => {
    const verifier = `op-${operator.slice("draw.".length).replaceAll(".", "-").toLowerCase()}`;
    const covering = matrix.rows.filter(row => {
      const added = row.steps.findIndex(step => JSON.stringify(step).includes(`"procedural2d-play-catalogue.neuron.${operator}"`));
      return added >= 0 && row.steps.slice(added).some(step => "id" in step && step.id === verifier);
    });
    expect(covering.length).toBeGreaterThan(0);
  });
});
