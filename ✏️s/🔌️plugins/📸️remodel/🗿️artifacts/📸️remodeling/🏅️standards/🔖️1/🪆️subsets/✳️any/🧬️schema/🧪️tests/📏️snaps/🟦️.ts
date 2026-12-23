/** 📏️ Every slider snap of the remodeling schemas is a value the schema itself accepts; ajv decides. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Glob } from "bun";
import { join } from "node:path";

test("every snap lies within the bounds of its field", async () => {
  const root = join(import.meta.dir, "../..");
  const ajv = new Ajv({ strict: false, validateFormats: false });
  const outside: string[] = [];
  let checked = 0;
  const walk = (node: unknown, path: string): void => {
    if (node === null || typeof node !== "object") return;
    const { type, minimum, maximum, exclusiveMinimum, exclusiveMaximum, "x-semio-ui": ui } = node as Record<string, any>;
    for (const snap of ui?.snaps ?? []) {
      checked += 1;
      if (!ajv.validate(JSON.parse(JSON.stringify({ type, minimum, maximum, exclusiveMinimum, exclusiveMaximum })), snap)) outside.push(`${path}: ${snap}`);
    }
    for (const [key, child] of Object.entries(node)) walk(child, `${path}/${key}`);
  };
  for await (const file of new Glob("**/*.json").scan(root)) walk(await Bun.file(join(root, file)).json(), file);
  expect(checked).toBeGreaterThan(0);
  expect(outside).toEqual([]);
});
