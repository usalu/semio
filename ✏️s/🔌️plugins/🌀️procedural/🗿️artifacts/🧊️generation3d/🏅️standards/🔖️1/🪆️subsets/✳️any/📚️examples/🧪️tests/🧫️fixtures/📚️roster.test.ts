import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import Ajv from "ajv";
import fixture from "./📚️roster.json";

const root = new URL("../../../../../../../", import.meta.url);
const subset = "🏅️standards/🔖️1/🪆️subsets/✳️any/";
const read = (path: string) => readFileSync(new URL(path, root), "utf8");

test("the catalogue is the only example roster and every row is named in two languages", () => {
  const entry = { type: "object", required: ["id", "directory", "en", "de"], properties: { id: { type: "string", pattern: "^[a-z-]+$" }, en: { type: "string", minLength: 1 }, de: { type: "string", minLength: 1 } } };
  expect(new Ajv().validate({ type: "array", uniqueItems: true, items: entry }, fixture.examples)).toBe(true);
  const order = [...read(`${subset}📚️examples/📚️catalogue/🦀️.rs`).matchAll(/art_generation3d_(\w+)::source/g)].map((match) => match[1].replaceAll("_", "-"));
  expect(order).toEqual(fixture.examples.map((example) => example.id));
  for (const example of fixture.examples) {
    const module = `${subset}📚️examples/${example.directory}/🦀️.rs`;
    expect(existsSync(new URL(module, root))).toBe(true);
    expect(read(module)).toContain(`LocalizedLabel::native("${example.en}", "${example.de}")`);
  }
  for (const manifest of ["🦀️.rs", `${subset}👁️viewer/📜️viewer-manifest/🦀️.rs`]) {
    expect(read(manifest)).toContain("examples().iter()");
    expect(read(manifest)).not.toContain("PROCEDURAL_EXAMPLE_");
  }
});
