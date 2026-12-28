import { expect, test } from "bun:test";
import { inspect } from "node:util";
import cases from "./🔣️.json" with { type: "json" };
import { noticeWordsV1 } from "../🟦️.ts";

test("everything that reaches a banner is words in English and German", () => {
  for (const row of cases.cases) {
    expect(noticeWordsV1(row.value, "en")).toBe(row.en);
    expect(noticeWordsV1(row.value, "de-CH")).toBe(row.de);
  }
});

test("errors read their message and never the object tag another stringifier would print", () => {
  expect(noticeWordsV1(new Error("No room."), "en")).toBe("No room.");
  expect(noticeWordsV1(new Error(String({ a: 1 })), "en")).not.toContain("[object");
  expect(String({ a: 1 })).toBe("[object Object]");
  expect(inspect(noticeWordsV1([{ message: "a" }, { message: "b" }], "en"))).toBe("'a b'");
});

test("a manifest label follows the chosen terminology", () => {
  expect(noticeWordsV1(cases.cases[2]!.value, "de", "reuse")).toBe("Kasten");
});
