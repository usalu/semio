/** 🧺️ Checks stable oneof field numbers against protobuf wire bytes. */
import { expect, test } from "bun:test";
import { parse } from "protobufjs";
import { readFileSync } from "node:fs";
import { planTwins } from "../../🟦️.ts";
import { renderProtobuf } from "../../🛰️protobuf/🟦️.ts";
import type { Node, SchemaModule } from "../../🧩️model/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

function render(order: string[], numbers?: unknown): string {
  const payloads = order.map(name => ({ dir: "", jsonPath: "", id: `https://example.test/aggregate/${name}.json`, twins: [], definitions: new Map(), schema: { title: name, type: "object", properties: { value: { type: "integer", minimum: 0, maximum: 4294967295 } }, required: ["value"] } } satisfies SchemaModule));
  const schema: Node = { title: "Aggregate", oneOf: payloads.map(payload => ({ $ref: payload.id })), ...(numbers === undefined ? {} : { "x-semio-protobuf-field-numbers": numbers }) };
  const module: SchemaModule = { dir: "", jsonPath: "", id: "https://example.test/aggregate/root.json", schema, twins: ["protobuf"], definitions: new Map() };
  return renderProtobuf(module, new Map(payloads.map(payload => [payload.id, payload])));
}

test("oneof numbers bind variants across reordering and preserve old bytes", () => {
  for (const order of [fixture.order, [...fixture.order].reverse()]) {
    const type = parse(render(order, fixture.numbers)).root.lookupType("semio.aggregate.Aggregate");
    expect(Object.fromEntries(type.fieldsArray.map(field => [field.name, field.id]))).toEqual({ alpha: 1, beta: 2, new: 4 });
    expect(type.decode(Buffer.from(fixture.oldWire, "hex")).toJSON()).toEqual({ beta: { value: 7 } });
    expect(Buffer.from(type.encode(type.fromObject({ new: { value: 9 } })).finish()).toString("hex")).toBe(fixture.newWire);
  }
  expect(parse(render(fixture.order)).root.lookupType("semio.aggregate.Aggregate").fields.new.id).toBe(2);
});
for (const numbers of fixture.invalid) test(`rejects invalid oneof map ${JSON.stringify(numbers)}`, () => {
  expect(() => render(fixture.order, numbers)).toThrow("protobuf field numbers");
});


test("EN 1997 committed tags and the strict aggregate projection remain stable", () => {
  const base = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any";
  const path = `${base}/🧬️schema/🧬️mutations/🛰️.proto`;
  const plan = planTwins(base, ["protobuf"]).find(plan => plan.path === path)!;
  const committed = readFileSync(path, "utf8");
  expect(plan.text).toBe(committed);
  const schema = JSON.parse(readFileSync(`${base}/🧬️schema/🧬️mutations/🔣️.json`, "utf8"));
  const type = parse(committed).root.lookupType("semio.s.norm_eurocode.en1997.En1997Mutation");
  for (const [variant, tag] of Object.entries(schema["x-semio-protobuf-field-numbers"])) {
    const field = type.fieldsArray.find(field => field.type === variant);
    expect(field?.id).toBe(tag);
  }
  expect(type.fields.changeFootingInterface.id).toBe(209);
  expect(type.fields.changeLoadCaseVerticalPerm.id).toBe(55);
  const payload = (name: string) => committed.match(new RegExp(`message ${name} \\{[^}]+\\}`))![0];
  const isolated = parse(`syntax = "proto3"; message Probe { oneof kind { ChangeLoadCaseVerticalPerm old = 55; ChangeFootingInterface current = 209; } } ${payload("ChangeLoadCaseVerticalPerm")} ${payload("ChangeFootingInterface")}`).root.lookupType("Probe");
  expect(isolated.decode(Buffer.from(fixture.en1997OldWire, "hex")).toJSON()).toEqual({ old: { footingId: "A", id: "B" } });
  expect(Buffer.from(isolated.encode(isolated.fromObject({ current: { id: "F" } })).finish()).toString("hex")).toBe(fixture.en1997NewWire);
});
