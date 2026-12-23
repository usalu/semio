import Ajv from "ajv";
import { XMLValidator } from "fast-xml-parser";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { PNG } from "pngjs";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { describe, expect, it } from "bun:test";
import { resolveBootQueryExampleId } from "../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔗️boot-query/🟦️.ts";
import { examplesForApp } from "../../../../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🗣️contributions-and-examples/🟦️.ts";

const subset = join(dirname(fileURLToPath(import.meta.url)), "../..");
const cases = JSON.parse(readFileSync(join(import.meta.dir, "🧫️cases/🧫️cases.json"), "utf8"));
const schema = JSON.parse(readFileSync(join(subset, "🧬️schema/🔣️.json"), "utf8"));
const dialect = cases.dialect;
const otherDialect = { ...dialect, artifactKind: "s.draw.drawing" };
const camel = (key: string) => key.replace(/-(\w)/g, (_, c: string) => c.toUpperCase());

/** 🧪️ Language-agnostic example-picker cases for the layout examples, validated against the layout JSON schema with ajv. */
describe("layout examples", () => {
  const manifestExamples = cases.examples.map((e: { id: string }) => ({ id: e.id, label: e.id, dialect }));
  it.each(cases.bootQuery)("resolves $search", (row: { search: string; fallback: string | null; resolved: string | null; offered: boolean }) => {
    const id = resolveBootQueryExampleId(row.search, row.fallback ?? undefined);
    expect(id ?? null).toBe(row.resolved);
    expect(examplesForApp(manifestExamples, { dialect }).some((e: { id: string }) => e.id === id)).toBe(row.offered);
  });
  it("offers every shipped id to the layout dialect and none to another", () => {
    expect(examplesForApp(manifestExamples, { dialect }).map((e: { id: string }) => e.id)).toEqual(["demo", "demo-session", "linked-asset"]);
    expect(examplesForApp(manifestExamples, { dialect: otherDialect })).toEqual([]);
  });
  it.each(cases.examples)("ships fixture of $id", (e: { fixture: string }) => {
    expect(readFileSync(join(subset, e.fixture), "utf8").length).toBeGreaterThan(8);
  });
  it("matches the schema: every required key but the nullable printTarget is a DSL section", () => {
    const validate = new Ajv({ strict: false }).compile({ type: "object", required: schema.required, properties: { schema: schema.properties.schema, printTarget: schema.properties.printTarget } });
    const sections = (cases.dslSections as string[]).map(camel);
    const missing = (schema.required as string[]).filter((k) => !sections.includes(k));
    expect(missing).toEqual(["printTarget"]);
    expect(schema.properties.printTarget.anyOf).toContainEqual({ type: "null" });
    for (const e of cases.examples.filter((x: { fixture: string }) => x.fixture.endsWith("dsl.semio"))) {
      const text = readFileSync(join(subset, e.fixture), "utf8");
      for (const section of cases.dslSections) expect(text).toContain(`${section}=`);
      expect(text).not.toContain("print-target");
    }
    expect(validate({ schema: "layout.layout", printTarget: null })).toBe(false);
    expect(validate.errors?.map((err) => err.params.missingProperty)).not.toContain("printTarget");
    expect(validate({ ...Object.fromEntries(sections.map((k) => [k, 0])), schema: "layout.layout", printTarget: null })).toBe(true);
    expect(validate({ ...Object.fromEntries(sections.map((k) => [k, 0])), schema: "layout.layout", printTarget: 7 })).toBe(false);
  });
  it.each(cases.documents)("ships $id with real card content and decodable assets", (e: { fixture: string; pages: number; frames: number; cardKinds: string[] }) => {
    const text = readFileSync(join(subset, e.fixture), "utf8");
    const pages = text.slice(text.search(/\spages=\[/));
    const cards = [...pages.matchAll(/card id=\S+ layer-id=\S+ card-kind=(\S+) content=("(?:\\.|[^"\\])*")/g)];
    expect([...pages.matchAll(/spread-id=/g)].length).toBe(e.pages);
    expect([...pages.matchAll(/(?:rect|text|image|card) id=\S+ layer-id=/g)].length).toBe(e.frames);
    expect([...new Set(cards.map((card) => card[1]))].sort()).toEqual(e.cardKinds);
    const filled = new Ajv({ strict: false }).compile({ type: "object", minProperties: 1, additionalProperties: { type: ["string", "number", "boolean"] } });
    for (const card of cards) expect(filled(JSON.parse(JSON.parse(card[2])))).toBe(true);
    for (const link of text.matchAll(/width=(\d+) height=(\d+)[^{}]*?proxy-data-url="data:([^;]+);base64,([^"]+)"/g)) {
      const bytes = Buffer.from(link[4], "base64");
      if (link[3] === "image/png") expect(PNG.sync.read(bytes)).toMatchObject({ width: Number(link[1]), height: Number(link[2]) });
      else if (link[3] === "image/svg+xml") expect(XMLValidator.validate(bytes.toString("utf8"))).toBe(true);
      else expect(new OBJLoader().parse(bytes.toString("utf8")).children.length).toBeGreaterThan(0);
    }
  });
});
