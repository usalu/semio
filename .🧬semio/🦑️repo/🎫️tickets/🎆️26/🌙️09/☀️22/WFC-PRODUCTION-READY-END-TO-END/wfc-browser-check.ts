/** 🧪️ Validates the portable WFC journey with Ajv and loads every admitted scenario through Bun. */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
const require = createRequire(import.meta.url);
const Ajv = require("ajv");
const cases = JSON.parse(readFileSync(new URL("./wfc-browser-cases.json", import.meta.url), "utf8"));
const schema = JSON.parse(readFileSync(new URL("./wfc-browser-schema.json", import.meta.url), "utf8"));
const validate = new Ajv().compile(schema);
if (!validate(cases)) throw new Error(JSON.stringify(validate.errors));
const missingSeed = structuredClone(cases);
missingSeed.variants[0].forms[0].args = {};
if (validate(missingSeed)) throw new Error("revision journey must require an authored seed form");
if (new Set(cases.variants.map((row: { variant: string }) => row.variant)).size !== 5) throw new Error("five distinct variants");
if (new Set(cases.variants.map((row: { port: number }) => row.port)).size !== 5) throw new Error("five distinct ports");
const { controlWorkloadForms, exampleLabels, nonDefaultExample, undoRedoWitness, createWfcScenario } = await import("./wfc-browser-scenario.ts");
const missingExamples = structuredClone(cases);
missingExamples.variants[0].examples.ids = ["flowers-24"];
if (validate(missingExamples)) throw new Error("example selection must require two examples");
const missingHistory = structuredClone(cases);
delete missingHistory.variants[0].history;
if (validate(missingHistory)) throw new Error("undo and redo must require an authored edit");
if (JSON.stringify(cases.acceptance.steps) !== "[106,101,107,102]") throw new Error("acceptance order");
if (undoRedoWitness("a", "b", "a", "b").redone !== true || undoRedoWitness("a", "a", "a", "a").edited || undoRedoWitness(null, "b", null, "b").undone || undoRedoWitness("a", "b", "b", "b").undone || undoRedoWitness("a", "b", "a", null).redone) throw new Error("undo and redo witness must fail on absence and on unchanged input");
if (nonDefaultExample([{ id: "a", label: "A" }], "A") !== null || nonDefaultExample([{ id: "a", label: "A" }, { id: "b", label: "B" }], "A")?.id !== "b") throw new Error("non-default example choice");
for (const row of cases.variants) {
  for (const locale of ["en", "de"]) {
    const forms = controlWorkloadForms(row, locale);
    if (row.workload.slots) {
      if (forms.length !== 256 || new Set(forms.map(form => form.args.id)).size !== 256 || forms.some(form => form.action !== "create-slot")) throw Error("public graph workload " + row.variant);
    } else if (forms.length !== 1 || forms[0]!.action !== (row.variant === "bitmap" ? "resize-output" : row.variant === "grid2d" ? "resize-grid" : "resizeGrid")) throw Error("public grid workload " + row.variant);
  }
  for (const locale of ["en", "de"] as const) {
    const listed = exampleLabels(row, locale);
    if (listed.length !== row.examples.ids.length || new Set(listed.map(example => example.label)).size !== listed.length || listed.some(example => example.label.trim() === "")) throw Error("example labels " + row.variant + " " + locale);
  }
  const acceptance = createWfcScenario(row.variant, false, false, true);
  if (JSON.stringify(acceptance.order) !== JSON.stringify(cases.acceptance.steps) || typeof acceptance.steps[106] !== "function" || typeof acceptance.steps[107] !== "function") throw new Error("acceptance scenario " + row.variant);
  const scenario = (await import("./wfc-browser-" + row.variant + ".ts")).timeTravelScenarioV1;
  if (scenario.variant !== row.variant || JSON.stringify(scenario.order) !== JSON.stringify(cases.steps)) throw new Error("scenario contract " + row.variant);
  if (resolve(import.meta.dir, "wfc-browser-" + row.variant + ".ts").length > 256) throw new Error("path budget");
}
console.log("WFC browser inputs: Ajv schema, five scenario exports, both-locale workload expansions, example labels read from source and the acceptance order pass");
