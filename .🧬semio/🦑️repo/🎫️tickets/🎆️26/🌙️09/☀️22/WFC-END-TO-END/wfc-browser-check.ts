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
const missingStep = structuredClone(cases);
delete missingStep.controlCoverage.step;
if (validate(missingStep)) throw new Error("browser journey must require an observed single step");
const missingPreview = structuredClone(cases);
delete missingPreview.controlCoverage.partialPreview;
if (validate(missingPreview)) throw new Error("browser journey must require a partial preview");
if (new Set(cases.variants.map((row: { variant: string }) => row.variant)).size !== 5) throw new Error("five distinct variants");
if (new Set(cases.variants.map((row: { port: number }) => row.port)).size !== 5) throw new Error("five distinct ports");
const { controlWorkloadForms, pausedStepAdvanced, worldStatusProjection } = await import("./wfc-browser-scenario.ts");
for (const status of ["Paused · Solving", "Pausiert · Lösen"]) {
  const before = { scope: "framework.toolRun.1", status, progress: "1/20", completed: 1, nativeStep: "3" };
  if (pausedStepAdvanced(before, { ...before, nativeStep: "4" })) throw Error("a trace row can arrive before the numeric step boundary");
  if (!pausedStepAdvanced(before, { ...before, completed: 2, progress: "2/20" })) throw Error("numeric step boundary without a new native trace row");
  const withoutCounter = { ...before, completed: null };
  if (pausedStepAdvanced(withoutCounter, { ...withoutCounter, nativeStep: "4" })) throw Error("a trace row cannot stand in for the public step count");
  if (pausedStepAdvanced(before, { ...before, completed: 3, progress: "3/20" })) throw Error("one paused step must reject multiple semantic turns");
  for (const unchanged of [null, before, { ...before, nativeStep: "2" }, { ...before, scope: "framework.toolRun.2", nativeStep: "4" }, { ...before, status: "Complete, ready to finalize", progress: "20/20" }]) {
    if (pausedStepAdvanced(before, unchanged)) throw Error("a completed, unrelated, or unchanged run is not a paused step");
  }
}
const statuses = JSON.parse(readFileSync(resolve(import.meta.dir, "../../../../../../../✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/status.json"), "utf8"));
for (const row of statuses) for (const locale of ["en", "de"]) {
  const actual = worldStatusProjection({ message: row[locale], solved: row.solved, cells: row.cells });
  if (JSON.stringify(actual) !== JSON.stringify({ solved: row.solved, total: row.cells })) throw Error("world status projection " + locale);
}
if (worldStatusProjection({ solved: "1", cells: 1 }) !== null) throw Error("invalid world status must be rejected");
for (const row of cases.variants) {
  for (const locale of ["en", "de"]) {
    const forms = controlWorkloadForms(row, locale);
    if (row.workload.slots) {
      if (forms.length !== 256 || new Set(forms.map(form => form.args.id)).size !== 256 || forms.some(form => form.action !== "create-slot")) throw Error("public graph workload " + row.variant);
    } else if (forms.length !== 1 || forms[0]!.action !== (row.variant === "bitmap" ? "resize-output" : row.variant === "grid2d" ? "resize-grid" : "resizeGrid")) throw Error("public grid workload " + row.variant);
  }
  const scenario = (await import("./wfc-browser-" + row.variant + ".ts")).timeTravelScenarioV1;
  if (scenario.variant !== row.variant || JSON.stringify(scenario.order) !== JSON.stringify(cases.steps)) throw new Error("scenario contract " + row.variant);
  if (resolve(import.meta.dir, "wfc-browser-" + row.variant + ".ts").length > 256) throw new Error("path budget");
}
console.log("WFC browser inputs: Ajv schema, five scenario exports and both-locale public workload expansions pass");
