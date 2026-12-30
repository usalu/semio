/** 🎬️ Checks the authored example choice against a neutral command fixture and Ajv. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import fixture from "./example-command.json";

test("the Raster example command requires a declared choice", () => {
  const definition = readFileSync(new URL("../🦀️.rs", import.meta.url), "utf8");
  const marker = `.command_args("${fixture.command}",`;
  const start = definition.indexOf(marker);
  expect(start).toBeGreaterThanOrEqual(0);
  const command = definition.slice(start, definition.indexOf(".command_args(", start + marker.length));
  const select = /ActionArgDef::select\("([^"]+)",[\s\S]*?\]\)(\.required\(\))?/u.exec(command);
  expect(select?.[1]).toBe(fixture.argument);
  const options = [...command.matchAll(/ActionArgOption::new\("([^"]+)"/gu)].map(match => match[1]);
  expect(options).toEqual(fixture.options);
  const schema = {
    type: "object",
    required: select?.[2] ? [fixture.argument] : [],
    properties: { [fixture.argument]: { type: "string", enum: options } },
  };
  const validate = new Ajv().compile(schema);
  for (const { input, allowed } of fixture.cases) expect(validate(input), JSON.stringify(input)).toBe(allowed);
});
