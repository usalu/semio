/** 🧭️ Authored trace sections resolve the same ordered rows as the runtime catalogue. */
import { Database } from "bun:sqlite";
import selectors from "./🔬️unit/🔣️selectors.json" with { type: "json" };
import { expect, test } from "bun:test";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };

type Trace = {
  code: string;
  specIds: string[];
  items: {
    id: string;
    description: { en: string; de: string };
    realisation: { kind: "check"; checks: string[] } | { kind: "data" | "design-case" | "not-modelled" } | { kind: "out-of-scope"; edition: string; source: string; reason: { en: string; de: string } };
  }[];
  sections: { id: string; specIds: string[] }[];
  inputChecks?: { pattern: string; reason: { en: string; de: string } }[];
  complete?: boolean;
};

test("all Norm overviews show every authored trace row in its declared section order", () => {
  const artifacts = join(import.meta.dir, "../../../🗿️artifacts");
  const families = readdirSync(artifacts).filter(name => /(?:en\d+|din\d+|iso\d+|vdi\d+)$/.test(name));
  const validate = semioSchemaAjvV1({ strict: true, allErrors: true }).compile<Trace>(schema);
  expect(families).toHaveLength(15);
  for (const family of families) {
    const directory = join(artifacts, family, "🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace");
    const document: unknown = JSON.parse(readFileSync(join(directory, "🔣️.json"), "utf8"));
    if (!validate(document)) throw new Error(family + " " + JSON.stringify(validate.errors));
    expect(new Set(document.sections.flatMap(section => section.specIds)), family).toEqual(new Set(document.specIds));
    const rust = readFileSync(join(directory, "🦀️.rs"), "utf8");
    const rows = [...rust.matchAll(/^    SpecTrace::new\("([^"]+)",.+$/gm)];
    expect(rows.map(row => row[1]), family).toEqual(document.specIds);
    expect(document.items.map(item => item.id), family).toEqual(document.specIds);
    for (const [index, item] of document.items.entries()) {
      const row = rows[index]![0];
      expect(row, item.id).toContain(`SpecText::new(${JSON.stringify(item.description.en)}, ${JSON.stringify(item.description.de)})`);
      if (item.realisation.kind === "check") {
        expect(row, item.id).toContain(`Realisation::Check(&[${item.realisation.checks.map(check => JSON.stringify(check)).join(", ")}])`);
      }
    }
    if (document.code === "en1991") {
      const scoped = document.items.filter(item => item.realisation.kind === "out-of-scope");
      expect(scoped.map(item => item.id)).toEqual(["E17.10"]);
      expect(document.items.some(item => item.realisation.kind === "not-modelled")).toBe(false);
      const realisation = scoped[0]!.realisation;
      if (realisation.kind !== "out-of-scope") throw new Error("Missing edition scope");
      const row = rows[document.specIds.indexOf("E17.10")]![0];
      expect(row).toContain(`Realisation::OutOfScope { edition: ${JSON.stringify(realisation.edition)}, source: ${JSON.stringify(realisation.source)}`);
      const validateRealisation = semioSchemaAjvV1({ strict: true }).compile({
        definitions: schema.definitions, $ref: "#/definitions/Realisation",
      });
      expect(validateRealisation({ ...realisation, edition: " " })).toBe(false);
      expect(validateRealisation({ ...realisation, source: "http://example.test/" })).toBe(false);
      expect(validateRealisation({ ...realisation, source: "https:///path" })).toBe(false);
      expect(validateRealisation(realisation)).toBe(true);
    }
    const sections = [...rust.matchAll(/^    SpecTraceSection \{ id: "spec-trace-([^"]+)", .+ rows: &\[([\d, ]+)\] \},$/gm)];
    expect(sections.map(row => ({
      id: row[1],
      specIds: row[2]!.split(", ").map(index => rows[Number(index)]?.[1]),
    })), family).toEqual(document.sections.map(section => ({ id: section.id, specIds: section.specIds })));
  }
});

test("qualified trace check selectors agree with independent SQLite glob matching", () => {
  const validate = semioSchemaAjvV1({ strict: true }).compile({
    definitions: schema.definitions, $ref: "#/definitions/CheckRealisation",
  });
  for (const selector of ["en1998.1.isolation.*", "en1998.2.*.base.*"]) {
    expect(validate({ kind: "check", checks: [selector] }), selector).toBe(true);
  }
  for (const selector of ["*", "en1998.2.**", "en1998.2.*.base.*.part.*"]) {
    expect(validate({ kind: "check", checks: [selector] }), selector).toBe(false);
  }
  const db = new Database(":memory:");
  try {
    const query = db.query<{ matched: number }, [string, string, string, string, string]>(
      "SELECT CASE WHEN ?1 = '' OR substr(?1, 1, 1) = '*' OR instr(?1, '**') > 0 THEN 0 WHEN instr(?2, '*') = 0 THEN instr(?3, ?4) > 0 ELSE ?5 GLOB replace(?1, '*', '?*') END AS matched",
    );
    for (const [selector, id, expected] of selectors) {
      expect(query.get(selector, selector, id, selector, id)?.matched, selector + " on " + id).toBe(Number(expected));
    }
  } finally { db.close(); }
});

test("input checks need a whole qualified pattern and a reason in both languages", () => {
  const validate = semioSchemaAjvV1({ strict: true }).compile({ definitions: schema.definitions, ...schema.properties.inputChecks });
  const reason = { en: "Judges only the entered data.", de: "Beurteilt nur die eingegebenen Daten." };
  for (const pattern of ["en1998.site.consistency", "en1998.5.*.owner", "din4108-2.*.*-*"]) {
    expect(validate([{ pattern, reason }]), pattern).toBe(true);
  }
  for (const pattern of ["*", ".owner", "en1998.", "en1998.*", "en1998.5.**"]) {
    expect(validate([{ pattern, reason }]), pattern).toBe(false);
  }
  expect(validate([{ pattern: "en1998.5.*.owner", reason: { en: reason.en } }])).toBe(false);
  expect(validate([])).toBe(false);
});
