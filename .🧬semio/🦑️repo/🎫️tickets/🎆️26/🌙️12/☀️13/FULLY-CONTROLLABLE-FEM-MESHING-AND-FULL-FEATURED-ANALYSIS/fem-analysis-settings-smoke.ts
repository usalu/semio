import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const [dimension, address] = process.argv.slice(2);
if ((dimension !== "2d" && dimension !== "3d") || !address) throw Error("Pass 2d or 3d and a developer origin");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1") throw Error("Use a local developer origin");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const out = join(import.meta.dir, "🗑️generated", "analysis-settings-" + dimension + "-" + url.port);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
const steps: string[] = [];
const receiptUrl = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
async function digest() {
  const response = await fetch(receiptUrl);
  const data = await response.json() as { wasmSha256?: string };
  if (!response.ok || !data.wasmSha256 || !/^[0-9a-f]{64}$/.test(data.wasmSha256)) throw Error("Missing component receipt");
  return data.wasmSha256;
}
const wasmSha256 = await digest();
if (process.env.FEM_EXPECTED_DIGEST && process.env.FEM_EXPECTED_DIGEST !== wasmSha256) throw Error("Unexpected serving component");
const fixture = JSON.parse(readFileSync(join(root, "✏️s/🔌️plugins/🏗️fem/🧪️tests/🎚️config/settings-count-inputs.json"), "utf8"));

const fields = [
  { label: "Modal Count", key: "summary.modal-count", arg: "modalCount", increase: 1 },
  { label: "Buckling Count", key: "summary.buckling-count", arg: "bucklingCount", increase: 1 },
  { label: "Deformation Scale", key: "summary.deformation-scale", arg: "deformationScale", increase: 1 },
  { label: "Eigenvalue Iteration Limit", key: "analysis.solver.eigen-iterations", arg: "eigenMaxIterations", increase: 10 },
] as const;
type Field = typeof fields[number];
async function control(field: Field) {
  const result = await ctx.field(field.label, [field.key]);
  if (!result) throw Error(field.label + " field is missing");
  return result;
}
async function read(field: Field) {
  const raw = await ctx.readField(await control(field));
  if (!raw) throw Error(field.label + " has no stored value");
  return Number(raw);
}
async function verify(expected: readonly number[]) {
  if (!await ctx.toSummary()) throw Error("Could not open analysis inspector");
  let values: number[] = [];
  if (await ctx.until(async () => {
    values = await Promise.all(fields.map(read));
    return values.every((value, i) => value === expected[i]);
  }, 20_000, 120) < 0) throw Error("Expected " + JSON.stringify(expected) + ", read " + JSON.stringify(values));
}
async function history(action: "Undo" | "Redo") {
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: action, exact: true }).first().click();
}

try {
  await ctx.init();
  await ctx.boot(90_000);
  if (!await ctx.toSummary()) throw Error("Could not open analysis inspector");
  const initial = await Promise.all(fields.map(read));
  if (initial.some(value => !Number.isFinite(value))) throw Error("At least one analysis setting is not a finite input");
  const current = [...initial];
  for (const [i, field] of fields.entries()) {
    const next = initial[i] + field.increase;
    await ctx.setField(await control(field), next);
    current[i] = next;
    await verify(current);
    await history("Undo");
    current[i] = initial[i];
    await verify(current);
    await history("Redo");
    current[i] = next;
    await verify(current);
    steps.push(field.label + " edited " + initial[i] + " → " + next + ", undone, and redone");
  }
  const patch = { modalCount: current[0] + 1, deformationScale: current[2] + 1 };
  const expected = [patch.modalCount, current[1], patch.deformationScale, current[3]];
  ctx.verbKinds = new Map([["setAnalysisSettings", "command"]]);
  const result = await ctx.runAction("setAnalysisSettings", patch, { win: "model", timeout: 30_000 });
  if (!result.pass || !result.observed.includes("via command")) throw Error(result.observed);
  await verify(expected);
  await history("Undo");
  await verify(current);
  await history("Redo");
  await verify(expected);
  steps.push("typed command edited two supplied values and retained the two omitted values");
  const rejected = fixture.vectors.filter(test => typeof test.input === "number" && test.decoded === null);
  for (const [i, field] of [fields[0], fields[1], fields[3]].entries()) {
    const test = rejected[i];
    const input = await control(field);
    const [min, max] = fixture.authoringRanges[field.arg];
    const projectedMin = await input.loc.getAttribute("min");
    const projectedMax = await input.loc.getAttribute("max");
    if (projectedMin === null || projectedMax === null || Number(projectedMin) !== min || Number(projectedMax) !== max) {
      throw Error(field.label + " omitted its portable command range");
    }
    await ctx.setField(input, test.input);
    const invalid = await input.loc.getAttribute("aria-invalid") === "true";
    if ((test.input < min || test.input > max) && !invalid) throw Error(field.label + " presented an out-of-range draft as admissible");
    await input.loc.press("Escape");
    await ctx.panel("Inspection", false);
    await ctx.panel("Inspection", true);
    await verify(expected);
    steps.push(field.label + " preserved its stored value after " + test.input);
  }
  await history("Undo");
  await verify(current);
  await history("Redo");
  await verify(expected);
  steps.push("invalid count edits added no history steps");
  if (await digest() !== wasmSha256) throw Error("Component changed during verification");
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: true, wasmSha256, steps }, null, 2));
  console.log("PASS " + dimension + " " + steps.join(" · "));
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: false, wasmSha256, steps, error: String(error), console: ctx.consoleSince(0) }, null, 2));
  await ctx.shot("analysis-settings-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
