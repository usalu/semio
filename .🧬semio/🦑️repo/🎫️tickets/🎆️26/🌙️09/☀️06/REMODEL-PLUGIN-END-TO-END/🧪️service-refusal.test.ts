import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import rows from "./🧫️service-refusal.json";
import { serviceRefusalSentenceV1, serviceRefusalTextV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🗣️refusal/🟦️.ts";

test("diagnostic codes and thrown refusals use the same authored translations", () => {
  using db = new Database(":memory:");
  for (const row of rows) for (const locale of ["en", "de"] as const) {
    const expected = db.query("select case when ?1 = 'de' then ?2 else ?3 end as text").get(locale, row.de, row.en) as { text: string | null };
    expect(serviceRefusalSentenceV1(row.code, locale)).toBe(expected.text);
    expect(serviceRefusalTextV1(new Error(row.code), locale)).toBe(expected.text);
  }
  expect(serviceRefusalTextV1("inference.capacity", "en")).toBeNull();
});
