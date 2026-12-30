/** 🧪️ Checks footing patch order, admission and unchanged protobuf identities. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import protobuf from "protobufjs";
import { parseEn1997FootingsPatch } from "../../🔺️diff/🟦️.ts";
import schema from "../../🔺️diff/🔣️.json" with { type: "json" };
import fixture from "./footings-patch.json" with { type: "json" };

test("footing patch retains its neutral wire fields and declaration order", () => {
  expect(Object.keys(schema.$defs.En1997FootingsPatch.properties)).toEqual(fixture.order);
  for (const row of fixture.cases) expect(parseEn1997FootingsPatch(row)).toEqual(row);
  const source = readFileSync(new URL("../../🔺️diff/🛰️.proto", import.meta.url), "utf8");
  const root = protobuf.parse(source).root;
  const type = root.lookupType("semio.s.norm_eurocode_ground.en1997.En1997FootingsPatch");
  for (const [field, tag] of Object.entries(fixture.tags)) expect(type.fields[field].id).toBe(tag);
  const decoded = type.toObject(type.decode(Buffer.from(fixture.wireHex, "hex"))) as Record<string, unknown>;
  expect(decoded.baseInterfaceFrictionDeg).toBe(0.5);
  expect(decoded.clearBaseInterfaceFrictionDeg).toBe(true);
  expect(decoded.baseInterfaceReference).toBe("ref");
  expect(decoded.clearBaseInterfaceReference).toBe(true);
  expect(decoded.loadCases).toEqual({});
});
