/** 🧭️ Law: a change runs only the journeys it affects — the selection over the real generation3d suite matches every vector and the independent Python oracle; a label renamed in a catalogue selects exactly the journeys that show a label of that catalogue; the suite and its matrix agree (one journey per row plus mount, every label resolves in both languages, no label is spelled); and Ajv admits the real suite like the in-repo validator.
 * @see ../🟦️.ts */
import Ajv2020 from "ajv/dist/2020.js";
import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import { admitMatrixLabelsV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { productLabelCataloguesV1 } from "../../🏷️catalogues/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import vectors from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { adoptJourneyCatalogV1 } from "../🏃️execution/🟦️.ts";
import { osDevJourneyTestsV1, parseJourneySuiteV1, readJourneySuiteV1, selectAffectedJourneysV1 } from "../🟦️.ts";

const workspace = findWorkspaceRoot(), here = dirname(fileURLToPath(import.meta.url)), { suite, matrix } = readJourneySuiteV1(workspace, vectors.suite);

describe("affected journeys", () => {
  test("the Python oracle agrees with every vector", () => {
    const oracle = spawnSync("python3", ["-I", join(here, "🐍️.py"), workspace], { encoding: "utf8" });
    expect(oracle.status, oracle.stderr).toBe(0);
    expect(JSON.parse(oracle.stdout).failures).toEqual([]);
  });
  for (const row of vectors.cases) test(row.name, () => {
    expect(selectAffectedJourneysV1(vectors.suite, suite, matrix, row.changed).map(journey => journey.id)).toEqual(row.selected);
  });
  test("no change list selects every journey", () => {
    expect(selectAffectedJourneysV1(vectors.suite, suite, matrix, undefined).map(journey => journey.id)).toEqual(vectors.all);
  });
});

describe.each([
  { app: "generation2d", suitePath: "✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json" },
  { app: "generation3d", suitePath: vectors.suite },
])("$app journey suite", ({ app, suitePath }) => {
  const { suite, matrix } = readJourneySuiteV1(workspace, suitePath);

  test("Ajv admits the real suite and the in-repo parser admits it with its matrix", () => {
    const value = JSON.parse(readFileSync(join(workspace, suitePath), "utf8"));
    expect(new Ajv2020({ strict: false }).compile(schema)(value)).toBe(true);
    expect(() => parseJourneySuiteV1({ ...value, journeys: value.journeys.slice(1) }, JSON.parse(readFileSync(join(workspace, value.matrix), "utf8")))).toThrow("one journey per matrix row");
  });
  test("every label resolves in English and German and none is spelled", () => {
    const labels = admitMatrixLabelsV1(matrix, productLabelCataloguesV1(workspace, suite.catalogues));
    expect(Object.keys(labels).length).toBeGreaterThan(0);
    for (const pair of Object.values(labels)) expect(pair.en.length * pair.de.length).toBeGreaterThan(0);
    expect(JSON.stringify(matrix.mount) + JSON.stringify(matrix.rows.map(row => row.steps))).not.toMatch(/"name":\{|"text":\{|"(?:selector|css|xpath|testId)"/u);
  });
  test("the supplied registrar receives both language cases", async () => {
    const names: string[] = [];
    await osDevJourneyTestsV1(suitePath, "export", (name) => { names.push(name); });
    expect(names).toEqual([`${app} export en`, `${app} export de`]);
  });
  test("the example journey observes a round trip through the viewer", () => {
    const steps = matrix.rows.find(row => row.id === "examples")!.steps;
    for (const role of ["viewer", "editor"]) {
      const id = `playground.navbar.roles.${role}`;
      const click = steps.findIndex(step => step.do === "click" && step.target.id === id);
      expect(click).toBeGreaterThanOrEqual(0);
      expect(steps[click + 1]).toMatchObject({ do: "expect", target: { role: "button", id }, state: { pressed: "true" } });
    }
    expect(steps.findIndex(step => step.do === "click" && step.target.id === "playground.navbar.roles.viewer"))
      .toBeLessThan(steps.findIndex(step => step.do === "click" && step.target.id === "playground.navbar.roles.editor"));
  });
  test("every journey file declares exactly its own journey", () => {
    for (const journey of suite.journeys) {
      const entry = readFileSync(join(workspace, journey.file), "utf8");
      expect(entry).toContain('import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";');
      const calls = [...entry.matchAll(/\bosDevJourneyTestsV1\s*\(/gu)];
      expect(calls).toHaveLength(1);
      const prefix = `osDevJourneyTestsV1("${suitePath}", "${journey.id}", test`;
      const call = entry.slice(calls[0]!.index);
      expect(call.startsWith(prefix)).toBe(true);
      expect(call.slice(prefix.length)).toMatch(/^\s*(?:\)|,\s*[$\w]+\s*\))/u);
    }
  });
});

describe("generation2d affected preview journeys", () => {
  const vectors2 = JSON.parse(readFileSync(join(here, "🧫️fixtures", "generation2d.json"), "utf8"));
  const { suite, matrix } = readJourneySuiteV1(workspace, vectors2.suite);
  for (const row of vectors2.cases) test(row.name, () => {
    expect(selectAffectedJourneysV1(vectors2.suite, suite, matrix, row.changed).map(journey => journey.id)).toEqual(row.selected);
  });
});

describe("generated plugin catalog wiring", () => {
  const withCatalog = <T>(value: string | undefined, run: () => T): T => {
    const before = process.env.SEMIO_PLUGIN_CATALOG;
    if (value === undefined) delete process.env.SEMIO_PLUGIN_CATALOG; else process.env.SEMIO_PLUGIN_CATALOG = value;
    try { return run(); } finally { if (before === undefined) delete process.env.SEMIO_PLUGIN_CATALOG; else process.env.SEMIO_PLUGIN_CATALOG = before; }
  };
  test("a run without a launcher catalog adopts the published one for the activation and every child it starts", () => {
    const root = withCatalog(undefined, () => { const adopted = adoptJourneyCatalogV1(workspace); expect(process.env.SEMIO_PLUGIN_CATALOG).toBe(adopted); return adopted; });
    expect(readFileSync(join(root, "🎠️playgrounds.json"), "utf8")).toContain("variant");
  });
  test("an explicit launcher catalog wins and becomes absolute", () => {
    expect(withCatalog("out/cat", () => adoptJourneyCatalogV1(workspace))).toBe(join(workspace, "out/cat"));
  });
  test("a repository without any generated catalog refuses in English and German", () => {
    const message = withCatalog(undefined, () => { try { adoptJourneyCatalogV1("/missing-repository"); } catch (error) { return (error as Error).message; } return ""; });
    expect(message).toContain("SEMIO_PLUGIN_CATALOG is not set");
    expect(message).toContain("SEMIO_PLUGIN_CATALOG ist nicht gesetzt");
  });
});
