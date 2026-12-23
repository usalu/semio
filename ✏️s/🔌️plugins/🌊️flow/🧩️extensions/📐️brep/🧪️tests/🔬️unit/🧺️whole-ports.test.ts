import { expect, test } from "bun:test";
import component from "../../🧩️component/🔣️.json";
import fixture from "../🧫️fixtures/🧺️whole-ports/🔣️.json";

type Port = { name: string; valueTypes: string[]; cardinality: string };

/** 🧺️ An independent reading of the packaged manifests against the whole-list port fixture. */
test("every packaged input declares its values and only fixture ports take a list whole", () => {
  for (const topic of component.manifest.topicContributions) {
    const operators = JSON.parse(topic.payload.manifestJson).contributes.operators as { id: string; inputs: Port[] }[];
    const inputs = operators.flatMap((operator) => operator.inputs.filter((input) => input.name !== "*").map((input) => ({ id: `${operator.id}.${input.name}`, ...input })));
    expect(inputs.filter((input) => input.valueTypes.length === 0)).toEqual([]);
    const whole = inputs.filter((input) => input.valueTypes.includes("list") || !["!", "?", "1"].includes(input.cardinality)).map((input) => input.id);
    expect(whole.sort()).toEqual(fixture.wholePorts);
  }
});
