import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import schema from "../../../../../../../../../🔨️modules/🛠️tool-machine/🧬️schema/🔣️node-graph-edit-rows/🔣️.json";
import fixture from "../🧫️fixtures/🔣️.json";
import { parseWireDrop, wireDropPort, wireDropRow, wireDropSections } from "../🟦️.ts";

const operators = fixture.operators as never as Parameters<typeof wireDropSections>[1];
const drop = parseWireDrop(JSON.stringify(fixture.drop))!;

describe("a wire dropped on nothing", () => {
  it("reads the engine's result and refuses anything else", () => {
    expect(drop).toEqual(fixture.drop as never);
    for (const refused of fixture.refusedDrops) expect(parseWireDrop(refused)).toBeNull();
  });

  it.each(fixture.cases)("offers the fitting ports for $id", ({ direction, valueTypes, ports }) => {
    const query = { direction: direction as "input" | "output", valueTypes };
    const found = Object.fromEntries(operators.flatMap((operator) => { const port = wireDropPort(operator, query); return port === null ? [] : [[operator.id, port]]; }));
    expect(found).toEqual(ports as Record<string, string>);
  });

  it("narrows the catalogue to fitting operators", () => {
    const item = (neuronKind: string) => ({ kind: "neuron", neuronKind, name: neuronKind, abbreviation: "", icon: "", summary: "" });
    const sections = [{ id: "s", title: "S", items: [{ ...item("x"), kind: "inputSlider" }], groups: [{ id: "g", title: "G", items: [item("math.add"), item("text.upper")] }, { id: "h", title: "H", items: [item("value.pi")] }] }];
    const [section, ...rest] = wireDropSections(sections as never, operators, drop);
    expect(rest).toEqual([]);
    expect(section!.items).toEqual([]);
    expect(section!.groups!.map((group) => group.items!.map((entry) => entry.neuronKind))).toEqual([["math.add"]]);
  });

  it("writes a row the shared edit schema admits, as ajv reads it", () => {
    const row = wireDropRow(drop, operators, "math.add", drop);
    expect(row).toEqual(fixture.row);
    expect(new Ajv({ strict: false }).validate(schema as object, { operations: [row] })).toBe(true);
    expect(wireDropRow(drop, operators, "text.upper", drop)).toBeNull();
  });
});
