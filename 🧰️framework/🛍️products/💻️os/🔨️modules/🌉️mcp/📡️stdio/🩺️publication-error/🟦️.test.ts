import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔣️.json" with {type: "json"};
import {publicationAdmissionErrorV1} from "./🟦️.ts";

test("publication admission errors retain their existing rendering", () => {
  using db = new Database(":memory:");
  const oracle = db.query("select case ?1 when 'error' then case ?2 when '' then 'Error' else 'Error: ' || ?2 end when 'null' then 'null' else cast(?2 as text) end as value");
  for (const row of cases) {
    const error = row.kind === "error" ? new Error(row.value as string) : row.value;
    expect(publicationAdmissionErrorV1(error)).toBe(row.rendered);
    expect(publicationAdmissionErrorV1(error)).toBe((oracle.get(row.kind, row.value) as {value: string}).value);
    expect(publicationAdmissionErrorV1(error)).toBe(String(error));
  }
});

test("unprintable errors do not escape the admission catch", () => {
  expect(publicationAdmissionErrorV1({toString() { throw Error("private"); }})).toBe("unprintable error");
  expect(publicationAdmissionErrorV1(Object.create(null))).toBe("unprintable error");
});
