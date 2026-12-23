/** 🔮️ `ajv` holds the samples of the `🧫️command-arguments` catalogue to the argument lists it names, and the catalogue covers every command row of the editor source. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import fixture from "../🧫️command-arguments/🔣️.json";

type Argument = { id: string; required: boolean; sample: string | number };
type Row = { args?: Argument[]; exempt?: string };

const commands = fixture.commands as unknown as Record<string, Row>;
const source = readFileSync(new URL("../../🎮️dispatch/🦀️.rs", import.meta.url), "utf8");
const rows = [...source.matchAll(/^\s+"(\w+)" as "[\w-]+" => /gm)].map((match) => match[1]!);

const schemaOf = (args: Argument[]) => ({
  type: "object",
  additionalProperties: false,
  required: args.filter((argument) => argument.required).map((argument) => argument.id),
  properties: Object.fromEntries(args.map((argument) => [argument.id, { type: typeof argument.sample }])),
});

describe("generation2d command arguments", () => {
  test("every command row of the editor is in the catalogue", () => {
    expect([...rows].sort()).toEqual(Object.keys(commands).sort());
  });

  for (const [command, row] of Object.entries(commands)) {
    test(command, () => {
      if (row.exempt) {
        expect(["input", "chrome", "runtime"]).toContain(row.exempt);
        return;
      }
      const validate = new Ajv2020().compile(schemaOf(row.args!));
      const all = Object.fromEntries(row.args!.map((argument) => [argument.id, argument.sample]));
      expect(validate(all)).toBe(true);
      for (const argument of row.args!.filter((argument) => argument.required)) {
        const { [argument.id]: _omitted, ...rest } = all;
        expect(validate(rest)).toBe(false);
      }
    });
  }
});
