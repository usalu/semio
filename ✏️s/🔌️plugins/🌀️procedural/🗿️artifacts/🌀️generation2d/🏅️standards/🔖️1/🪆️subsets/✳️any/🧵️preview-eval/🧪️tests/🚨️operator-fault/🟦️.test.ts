import { expect, test } from "bun:test";
import Ajv from "ajv";
import rows from "./🔣️.json";

test("the operator fault rows split into their two languages", () => {
  const validate = new Ajv().compile({ type: "array", minItems: 1, items: { type: "object", additionalProperties: false, required: ["message", "en", "de"], properties: { message: { type: "string" }, en: { type: "string" }, de: { type: "string" } } } });
  expect(validate(rows)).toBe(true);
  for (const { message, en, de } of rows) {
    const own = message.replace(/^(?:invalid input: )+/u, "");
    const halves = /^((?:(?! \/ ).)*) \/ ((?:(?! \/ ).)*)$/su.exec(own);
    expect([en, de]).toEqual(own === "" ? ["no message", "ohne Meldung"] : halves ? [halves[1]!, halves[2]!] : [own, own]);
  }
});
