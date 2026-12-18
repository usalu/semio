import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️window-observation.schema.json" with { type: "json" };
import fixture from "./🔣️window-observation.json" with { type: "json" };

test("exact-window observations retain owner, generation and guest selection bytes", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  const observation = (bytesBase64: string) => ({ version: 1, owner: fixture.owner, documentGeneration: "9", windowGeneration: "10", selection: { encoding: "json-utf8", bytesBase64 } });
  for (const row of fixture.cases) {
    const value = observation(row.selection);
    expect(validate(value)).toBe(true);
    expect(new TextDecoder("utf-8", { fatal: true }).decode(Uint8Array.from(atob(value.selection.bytesBase64), c => c.charCodeAt(0)))).toBe(row.json);
  }
  const valid = observation(fixture.cases[0]!.selection);
  expect(validate({ ...valid, owner: { ...valid.owner, windowId: "" } })).toBe(false);
  expect(validate({ ...valid, owner: { ...valid.owner, windowKindId: undefined } })).toBe(false);
  expect(validate({ ...valid, windowGeneration: "18446744073709551616" })).toBe(false);
  expect(validate({ ...valid, selection: { ...valid.selection, bytesBase64: "!" } })).toBe(false);
  expect(validate({ ...valid, selection: { ...valid.selection, guessed: true } })).toBe(false);
  expect(validate({ ...valid, receipt: "invented" })).toBe(false);
});
