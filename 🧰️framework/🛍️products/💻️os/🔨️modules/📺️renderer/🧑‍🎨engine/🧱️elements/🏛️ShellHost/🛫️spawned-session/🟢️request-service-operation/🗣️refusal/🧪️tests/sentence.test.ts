import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./sentence-cases.json" with {type:"json"};
import {serviceRefusalSentenceV1,serviceRefusalTextV1} from "../🟦️.ts";

import messages from "../🔣️.json" with { type: "json" };

test("service refusal strings share the error mapping and preserve localized copy", () => {
  using db = new Database(":memory:");
  const sql = db.query(`select case when ?1='inference.capacity' then 'busy'
    when ?1='installed-service.unavailable' then 'unavailable'
    when ?1 in ('inference-proposal: exact document owner required','inference-proposal: authenticated authority required') then 'sharedDocument' end kind`);
  for (const row of cases) {
    const { kind } = sql.get(row.message) as { kind: keyof typeof messages.labels | null };
    expect(kind).toBe(row.kind);
    for (const locale of ["en", "de-CH"]) {
      const expected = kind === null ? null : messages.labels[kind][locale === "en" ? "en" : "de"];
      expect(serviceRefusalSentenceV1(row.message, locale)).toBe(expected);
      expect(serviceRefusalTextV1(new Error(row.message), locale)).toBe(expected);
    }
  }
  for (const value of ["inference.capacity", null, {}, 42]) expect(serviceRefusalTextV1(value, "en")).toBeNull();
});
