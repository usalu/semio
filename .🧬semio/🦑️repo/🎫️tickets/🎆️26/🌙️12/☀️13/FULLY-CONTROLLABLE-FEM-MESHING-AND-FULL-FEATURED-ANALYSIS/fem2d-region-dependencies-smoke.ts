import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const url = new URL(process.argv[2] ?? "");
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1" || !url.port) throw Error("Use a local 2D editor origin");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const model = JSON.parse(readFileSync(join(import.meta.dir, "fem2d-region-dependencies.json"), "utf8"));
const receiptUrl = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
const digest = async () => {
  const response = await fetch(receiptUrl);
  const { wasmSha256 } = await response.json();
  if (!response.ok || !/^[0-9a-f]{64}$/.test(wasmSha256)) throw Error("Missing component receipt");
  return wasmSha256;
};
const wasmSha256 = await digest();
if (process.env.FEM_EXPECTED_DIGEST !== wasmSha256) throw Error("Unexpected serving component");
const out = join(import.meta.dir, "🗑️generated", "region-dependencies-" + url.port);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS["2d"], url: url.href }, browser, { out, shots: join(out, "shots") });
const regionRow = new RegExp(" · " + model.region.name + " ·");
const caseRow = new RegExp("^" + model.caseName + " · (\\d+) loads?", "i");
const steps: string[] = [];
const diagnostics: Record<string, unknown> = {};

async function command(action: string, args: Record<string, unknown>) {
  ctx.verbKinds ??= new Map();
  ctx.verbKinds.set(action, "command");
  const result = await ctx.runAction(action, args, { win: "model" });
  diagnostics[action] = result.observed;
  if (!result.pass || !result.observed.includes("via command")) throw Error(result.observed);
}

async function counts(): Promise<number[]> {
  const summary = await ctx.counts();
  await ctx.panel("Artifact", true);
  await ctx.expandGroup("Load Cases");
  const row = await ctx.findRow(caseRow);
  const loadCount = caseRow.exec((await row?.innerText())?.trim() ?? "")?.[1];
  if (summary?.Regions === undefined || summary?.Supports === undefined || loadCount === undefined) {
    throw Error("Missing authoritative tree counts " + JSON.stringify({ summary, loadCount }));
  }
  return [summary.Regions, summary.Supports, Number(loadCount)];
}

async function requireCounts(expected: number[]) {
  let actual: number[] = [];
  if (await ctx.until(async () => {
    actual = await counts();
    return actual.every((value, index) => value === expected[index]);
  }, 20_000, 120) < 0) throw Error("Expected region, support and load counts " + expected + " but saw " + actual);
}

async function idOf(pattern: RegExp, group: string): Promise<string> {
  const selected = await ctx.selectRow(pattern, { group });
  const id = selected.sel?.id;
  if (!selected.ok || !id) throw Error(selected.why ?? "Could not select " + pattern);
  return id;
}

async function exact(label: string, key: string, expected: number | string) {
  const control = await ctx.field(label, [key]);
  const text = control && (await ctx.readField(control)).trim();
  if (!text || (typeof expected === "number" ? Number(text) !== expected : text !== expected)) {
    throw Error(key + " stored " + text + " instead of " + expected);
  }
}

async function history(action: "Undo" | "Redo") {
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: action, exact: true }).first().click();
  await ctx.panel("History", false);
}

try {
  await ctx.init();
  await ctx.boot(90_000);
  const before = await counts();
  const materialId = await idOf(APPS["2d"].rows.material, "Materials");
  await command("addRegion", { ...model.region, materialId });
  const regionId = await idOf(regionRow, "Regions");
  const supportRow = new RegExp("^sup-[^ ]+ · " + regionId + " #" + model.support.edge + " · Ty(?:\\s|$)");
  const loadRow = new RegExp("^Edge load .* @ " + regionId + " #" + model.load.edge + "(?:\\s|$)");
  await command("addEdgeSupport", { ...model.support, regionId });
  await command("addEdgeLoad", { ...model.load, regionId, caseId: model.caseId });

  async function checkRows(): Promise<string[]> {
    const support = await idOf(supportRow, "Supports");
    await exact("Spring kx (N/m per m)", "support.spring-tx", model.support.springTx);
    const load = await idOf(loadRow, "Load Cases");
    for (const [component, label] of Object.entries({
      fx0: "Start Fx (N/m)", fy0: "Start Fy (N/m)", fx1: "End Fx (N/m)", fy1: "End Fy (N/m)",
    })) await exact(label, "load." + component, model.load[component]);
    await exact("Load Case", "load.case", model.caseName);
    return [support, load];
  }

  const dependencyIds = await checkRows();
  const attached = before.map(value => value + 1);
  await requireCounts(attached);
  await idOf(regionRow, "Regions");
  await ctx.inspTree().getByRole("button", { name: "Delete", exact: true }).last().click();
  await requireCounts(before);
  await history("Undo");
  await requireCounts(attached);
  if (await idOf(regionRow, "Regions") !== regionId) throw Error("Undo changed the region identity");
  const restored = await checkRows();
  if (restored.some((id, index) => id !== dependencyIds[index])) throw Error("Undo changed the dependency identities");
  await history("Redo");
  await requireCounts(before);
  if (await digest() !== wasmSha256) throw Error("Component changed during verification");
  steps.push("one Delete, Undo and Redo moved the region, its edge support and its edge load together");
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: true, wasmSha256, steps, regionId, dependencyIds, before, attached, diagnostics }, null, 2));
  console.log("PASS 2d " + steps.join(" · "));
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: false, wasmSha256, steps, diagnostics, error: String(error), console: ctx.consoleSince(0) }, null, 2));
  await ctx.shot("region-dependency-failure").catch(() => undefined);
  throw error;
} finally { await browser.close(); }
