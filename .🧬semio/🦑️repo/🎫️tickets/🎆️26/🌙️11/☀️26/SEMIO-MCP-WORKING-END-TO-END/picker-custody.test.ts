import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./picker-custody.schema.json";
import cases from "./picker-custody.json";

test("picker custody fixture is portable and preserves exact admitted identity", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const row of cases) {
    for (const identity of [row.admitted, row.issued]) {
      if (identity) for (const value of [identity.owner, identity.generation, identity.seq]) expect(BigInt(value) <= 18446744073709551615n).toBe(true);
    }
    const accepted = row.live && !row.delivered && row.issued !== null &&
      row.issued.owner === row.admitted.owner && row.issued.generation === row.admitted.generation &&
      row.issued.instance === row.admitted.instance && row.issued.seq === row.admitted.seq;
    expect(accepted, row.name).toBe(row.expected);
  }
});
