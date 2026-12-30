/** 🧭️ Independently checks the shared worksheet engagement fixture. */
import {expect, test} from "bun:test";
import Ajv from "ajv";
import fixture from "./engagement.json";

test("the localized navigation fixture is valid and addresses the same cell independently", () => {
  const schema = {type: "object", required: ["window", "sheetId", "sheetName", "en", "de", "goto"], properties: {
    window: {type: "string", minLength: 1}, sheetId: {type: "string", minLength: 1}, sheetName: {type: "string", minLength: 1},
    en: {type: "string"}, de: {type: "string"}, goto: {type: "object", required: ["en", "de", "address", "row", "column"], properties: {
      en: {type: "string"}, de: {type: "string"}, address: {type: "string", pattern: "^[A-Z]+[1-9][0-9]*$"}, row: {type: "integer", minimum: 1}, column: {type: "integer", minimum: 0}
    }, additionalProperties: false}
  }, additionalProperties: false};
  expect(new Ajv({strict: true}).validate(schema, fixture)).toBe(true);
  expect(fixture.en).toBe(`Find in ${fixture.sheetName}`);
  expect(fixture.de).toBe(`In ${fixture.sheetName} suchen`);
  expect(fixture.goto.en).toBe("Go to cell, e.g. A1");
  expect(fixture.goto.de).toBe("Gehe zu Zelle, z. B. A1");
  const [, letters, row] = /^([A-Z]+)([1-9][0-9]*)$/u.exec(fixture.goto.address)!;
  const column = [...letters!].reduce((number, letter) => number * 26 + letter.charCodeAt(0) - 64, 0) - 1;
  expect([Number(row), column]).toEqual([fixture.goto.row, fixture.goto.column]);
});
