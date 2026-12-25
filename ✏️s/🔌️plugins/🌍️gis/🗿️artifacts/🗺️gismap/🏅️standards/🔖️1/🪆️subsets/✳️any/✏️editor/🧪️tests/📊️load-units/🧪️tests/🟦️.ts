import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import law from "../🔣️.json";
import schema from "../🧬️schema/🔣️.json";

const source = readFileSync(new URL("../🦀️.rs", import.meta.url), "utf8");

test("the load-unit cases satisfy their schema", () => {
  expect(new Ajv({ strict: true }).compile(schema)(law)).toBe(true);
});

test("the law names the fixture terms in order", () => {
  expect(source).toContain(`const TERMS: [&str; 6] = [${law.terms.map((term) => `"${term}"`).join(", ")}];`);
});
