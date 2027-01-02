import { expect, test } from "bun:test";
import { Ajv2020 } from "ajv/dist/2020.js";
import { releaseSiteV1 } from "../🟦️.ts";
import schema from "../../🪪️site/🧬️schema/🔣️.json" with { type: "json" };
import sites from "../../🪪️site/🔣️.json" with { type: "json" };
import fixture from "./ifc-site.json" with { type: "json" };

test("IFC release declares its exact component closure and bilingual text", () => {
  const validate = new Ajv2020({ strict: true }).compile(schema);
  expect(validate(sites), JSON.stringify(validate.errors)).toBe(true);
  const site = releaseSiteV1(fixture.variant);
  expect(site.host).toBe(fixture.host);
  expect(site.components).toEqual(fixture.components);
  expect(Object.keys(site.text)).toEqual(fixture.languages);
});
