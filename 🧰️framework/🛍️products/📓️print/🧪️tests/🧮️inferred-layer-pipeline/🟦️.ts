/** 🧮️ Language-neutral inferred layer fixtures executed by the print differential runner. */
import { defineTestAdapter, type AdapterContext } from "@semio-tech/framework/test/adapter";
import { vizInferenceChecks } from "@semio-tech/print-viz-inference/probes";
import { inferVizLayerTable } from "@semio-tech/print-viz-inference/transform";
import type { VizChartSpecification, VizLayerSpec, VizRow, VizTable } from "../../🧬️schema/📸️snapshot/📊️chart/🟦️.ts";

export type InferredLayerScenario = { readonly name: string; readonly rows: readonly VizRow[]; readonly layer: VizLayerSpec };

/** 🧪️ Runs an authored scenario using the production-owned layer inference. */
export function inferLayerScenario(scenario: InferredLayerScenario): { table: VizTable; deterministic: boolean; immutable: boolean } {
  const spec: VizChartSpecification = { width: 100, height: 80, margin: { left: 0, right: 0, top: 0, bottom: 0 }, language: "en", tables: [{ name: "data", columns: [...new Set(scenario.rows.flatMap(Object.keys))], rows: scenario.rows }], layers: [scenario.layer] };
  const before = JSON.stringify(spec), table = inferVizLayerTable(spec, scenario.layer);
  return { table, deterministic: JSON.stringify(table) === JSON.stringify(inferVizLayerTable(spec, scenario.layer)), immutable: before === JSON.stringify(spec) };
}

/** 🧮️ The layer checks of one Examples row: its own, its variants and its fixture, by one role. */
async function rowProjection(ctx: AdapterContext, role: "subject" | "oracle") {
  const row = ctx.row();
  const checks = (await vizInferenceChecks("quick")).filter((check) => check.module === "layer" && (check.name === row || check.name.startsWith(`${row}-`) || check.name === `fixture-${row}`));
  if (checks.length === 0) throw new Error(`no layer check answers the row ${row}`);
  return { projection: Object.fromEntries(await Promise.all(checks.map(async (check) => [check.name, await check[role]()]))) };
}

/** 🚫️ The diagnostics of the invalid authored computations, by one role. */
async function diagnostics(role: "subject" | "oracle") {
  const checks = (await vizInferenceChecks("quick")).filter((check) => check.module === "layer" && check.name.startsWith("invalid-"));
  return { projection: Object.fromEntries(await Promise.all(checks.map(async (check) => [check.name, await check[role]()]))) };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "declarative-transforms": { subject: (ctx) => rowProjection(ctx, "subject"), oracle: (ctx) => rowProjection(ctx, "oracle") },
    "layout-determinism": { subject: (ctx) => rowProjection(ctx, "subject"), oracle: (ctx) => rowProjection(ctx, "oracle") },
    "invalid-computations": { subject: () => diagnostics("subject"), oracle: () => diagnostics("oracle") },
  },
});
