/** 🧪️ Proves schema-owned enum numbers survive order changes and refuse invalid maps. */
import { expect, test } from "bun:test";
import protobuf from "protobufjs";
import { renderProtobuf } from "../../🛰️protobuf/🟦️.ts";
import fixture from "./vectors.json" with { type: "json" };

function render(order: string[], numbers?: unknown): string {
  const node = { type: "string", enum: order, ...(numbers === undefined ? {} : { "x-semio-protobuf-enum-numbers": numbers }) };
  const schema = { title: "Probe", type: "object", properties: {} };
  const module = { dir: "", jsonPath: "", id: "https://example.test/enum/probe.json", schema, twins: ["protobuf" as const], definitions: new Map([["Kind", node]]) };
  return renderProtobuf(module, new Map());
}

test("explicit enum numbers survive reorder and absent maps remain ordinal", () => {
  for (const order of [fixture.order, ["zero", "low", "high"]]) {
    const parsed = protobuf.parse(render(order, fixture.numbers)).root.lookupEnum("semio.enum.Kind");
    expect(parsed.values.KIND_ZERO).toBe(0);
    expect(parsed.values.KIND_LOW).toBe(3);
    expect(parsed.values.KIND_HIGH).toBe(7);
  }
  expect(protobuf.parse(render(fixture.order)).root.lookupEnum("semio.enum.Kind").values).toEqual({ KIND_ZERO: 0, KIND_HIGH: 1, KIND_LOW: 2 });
});

test("invalid enum number maps fail closed", () => {
  for (const map of fixture.invalid) expect(() => render(fixture.order, map)).toThrow();
});
