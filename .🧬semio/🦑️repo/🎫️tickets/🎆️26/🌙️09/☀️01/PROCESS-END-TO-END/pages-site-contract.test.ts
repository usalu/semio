import Ajv from "ajv";
import { expect, test } from "bun:test";
import { admitStaticSiteV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧬️schema/🔣️.json" with { type: "json" };
import sites from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };

test("Process publication admits the site schema before packing", () => {
  const oracle = new Ajv({ strict: false }).compile({ definitions: schema.definitions, $ref: "#/definitions/Site" });
  expect(oracle(sites.process)).toBe(true);
  expect(admitStaticSiteV1(sites.process)).toEqual(sites.process);
  const invalidStorage = { ...sites.process, documentStorage: "filesystem" };
  expect(oracle(invalidStorage)).toBe(false);
  expect(() => admitStaticSiteV1(invalidStorage)).toThrow();
});
