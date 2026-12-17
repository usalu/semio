/** 🧪️ Verifies quantity enum wire identities with independent protobuf and GraphQL parsers. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import protobuf from "protobufjs";
import { buildSchema, isEnumType } from "graphql";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./quantity-enum-wire.json" with { type: "json" };

test("quantity kinds preserve existing protobuf tags and cover every declared kind", () => {
  const proto = protobuf.parse(readFileSync(new URL("../../🧬️schema/🛰️.proto", import.meta.url), "utf8")).root;
  const kind = proto.lookupEnum("semio.s.norm.compliance.check_report.QuantityKind");
  const quantity = proto.lookupType("semio.s.norm.compliance.check_report.Quantity");
  const gql = buildSchema(readFileSync(new URL("../../🧬️schema/🔗️.graphql", import.meta.url), "utf8")).getType("QuantityKind");
  if (!isEnumType(gql)) throw Error("QuantityKind must be a GraphQL enum");
  expect(gql.getValues().map(value => value.name)).toEqual(schema.definitions.QuantityKind.enum);
  const protoName = (name: string) => "QUANTITY_KIND_" + name.replace(/([a-z0-9])([A-Z])/g, "$1_$2").toUpperCase();
  for (const [name, tag] of Object.entries(fixture.tags)) expect(kind.values[protoName(name)]).toBe(tag);
  for (const row of fixture.examples) {
    const decoded = quantity.toObject(quantity.decode(Buffer.from(row.wireHex, "hex")), { enums: String });
    expect(decoded.kind).toBe(protoName(row.kind));
  }
});
