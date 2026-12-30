import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "./dwg-native-original-recovery.schema.json" with { type: "json" };
import fixture from "./dwg-native-original-recovery.cases.json" with { type: "json" };

test("neutral recovery vectors agree with closed schema and independent SQLite equality", () => {
  const valid = new Ajv({ strict: false }).compile(schema);
  expect(valid(fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    const query = db.query(`SELECT
      json_extract(?1,'$.state')='committed'
      AND json_extract(?1,'$.issuer')='verified'
      AND json_extract(?1,'$.holderPresent')=1
      AND json_extract(?1,'$.committed.operation')=json_extract(?1,'$.reopened.operation')
      AND json_extract(?1,'$.committed.holder')=json_extract(?1,'$.reopened.holder')
      AND json_extract(?1,'$.committed.identity.plugin')=json_extract(?1,'$.reopened.identity.plugin')
      AND json_extract(?1,'$.committed.identity.app')=json_extract(?1,'$.reopened.identity.app')
      AND json_extract(?1,'$.committed.identity.document')=json_extract(?1,'$.reopened.identity.document')
      AND json_extract(?1,'$.committed.identity.format')=json_extract(?1,'$.reopened.identity.format')
      AND json_extract(?1,'$.committed.identity.revision')=json_extract(?1,'$.reopened.identity.revision')
      AND (length(json_extract(?1,'$.committed.identity.revision'))<20 OR json_extract(?1,'$.committed.identity.revision')<='18446744073709551615')
      AND json_extract(?1,'$.committed.identity.plugin')=json_extract(?1,'$.deliveryIdentity.plugin')
      AND json_extract(?1,'$.committed.identity.app')=json_extract(?1,'$.deliveryIdentity.app')
      AND json_extract(?1,'$.committed.identity.document')=json_extract(?1,'$.deliveryIdentity.document')
      AND json_extract(?1,'$.committed.identity.format')=json_extract(?1,'$.deliveryIdentity.format')
      AND json_extract(?1,'$.committed.identity.revision')=json_extract(?1,'$.deliveryIdentity.revision')
      AND ?2=?3 AND ?4=?5 AS accepted`);
    for (const row of fixture.cases) {
      const actual = query.get(JSON.stringify(row),
        Buffer.from(row.committed.sourceHex, "hex"), Buffer.from(row.reopened.sourceHex, "hex"),
        Buffer.from(row.committed.archiveHex, "hex"), Buffer.from(row.reopened.archiveHex, "hex")) as {accepted:number};
      expect(Boolean(actual.accepted), row.name).toBe(row.expected);
    }
    expect(valid({ ...fixture, unexpected: true })).toBe(false);
    expect(valid({ ...fixture, cases: [{ ...fixture.cases[0], unexpected: true }] })).toBe(false);
    expect(valid({ ...fixture, cases: [{ ...fixture.cases[0], reopened: { ...fixture.cases[0]!.reopened, sourceHex: "xyz" } }] })).toBe(false);
  } finally { db.close(); }
});
