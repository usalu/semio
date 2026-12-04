import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import fixture from "./🔣️.json";

const plugins = new URL("../../../🔌️plugins/", import.meta.url);

for (const row of fixture.cases) {
  test(`${row.name} history selects the authored Pack record framing`, () => {
    const encoder = readFileSync(new URL(row.encoder, plugins), "utf8");
    const registration = readFileSync(new URL(row.registration, plugins), "utf8");
    const byField=row.framing==="tagged-field-record-body";
    const variant=byField ? 'VariantTag::Field("mutation")' : "VariantTag::Key";
    const registrationMacro=byField?"artifact_persisted_tagged_field_value_operation":"artifact_persisted_tagged_key_value_operation";
    const modes = row.framing.startsWith("tagged-") ? [
      encoder.split(/\r?\n/).some(line=>line.includes("tagged_value_binary::encode_op(")&&line.includes(variant)) ? row.framing : null,
      encoder.split(/\r?\n/).some(line=>line.includes("tagged_value_binary::decode_op(")&&line.includes(variant)) ? row.framing : null,
      registration.includes(`dsl::${registrationMacro}!(${row.name},`) ? row.framing : null,
    ] : [
      encoder.includes("pack_rt::encode_wire_value(") ? "record-body" : null,
      encoder.includes("pack_rt::decode_wire_value(") ? "record-body" : null,
      registration.includes(`dsl::artifact_persisted_wire_value_operation!(${row.name});`) ? "record-body" : null,
    ];
    const db = new Database(":memory:");
    try {
      const match = db.query<{ matched: number }, [string, string]>(
        "SELECT count(*) = 3 AS matched FROM json_each(?1) WHERE value = ?2",
      );
      expect(match.get(JSON.stringify(modes), row.framing)).toEqual({ matched: 1 });
      expect(registration).not.toContain(`original_pack_value_operation_receiving!(${row.name});`);
    } finally { db.close(); }
  });
}
