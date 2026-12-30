/** 🧪️ Checks foundation declaration order and independent protobuf wire identities. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import protobuf from "protobufjs";
import fixture from "./foundation-wire.json" with { type: "json" };

for (const path of ["../../🛰️.proto", "../../📸️snapshot/🛰️.proto"]) {
  test(`foundation fields preserve wire identity in ${path}`, () => {
    const source = readFileSync(new URL(path, import.meta.url), "utf8");
    const type = protobuf.parse(source).root.lookupType("semio.s.norm_eurocode_ground.en1997.SpreadFoundation");
    for (const [field, tag] of Object.entries(fixture.tags)) expect(type.fields[field].id).toBe(tag);
    const value = type.toObject(type.decode(Buffer.from(fixture.wireHex, "hex"))) as { id: string; loadCases: { id: string }[]; baseInterfaceFrictionDeg: number; baseInterfaceReference: string };
    expect(value.id).toBe(fixture.fields.id);
    expect(value.loadCases[0].id).toBe(fixture.fields.loadCaseId);
    expect(value.baseInterfaceFrictionDeg).toBe(fixture.fields.baseInterfaceFrictionDeg);
    expect(value.baseInterfaceReference).toBe(fixture.fields.baseInterfaceReference);
    const names = Object.keys(type.fields);
    expect(names.indexOf("baseInterfaceFrictionDeg")).toBeLessThan(names.indexOf("baseInterfaceReference"));
    expect(names.indexOf("baseInterfaceReference")).toBeLessThan(names.indexOf("loadCases"));
  });
}
